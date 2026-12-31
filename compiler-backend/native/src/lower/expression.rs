use std::rc::Rc;

use bitvec::prelude::{Lsb0, bitvec};
use functional::optimize::local_uses;
use functional::tree::{
    ArrayElement, BinaryOperator, Comparison as FunctionalComparison, EffectExpression, EffectLoop,
    EffectStatement, ExpressionId, ExpressionKind, GlobalId, PatternKind, PrimitiveType,
    RecordUpdate, Representation, UnaryOperator,
};
use smol_str::SmolStr;

use crate::error::{NativeResult, unsupported};
use crate::ir::{
    BlockId, Cleanup, Comparison, ForeignId, Instruction, Operand, Primitive, Terminator, Type,
    Value as Instruction_Value, Variable,
};
use crate::lower::evaluate::{literal_value, project, saturate_intrinsic};
use crate::lower::initialization::{GroupMember, Initialization};
use crate::lower::value::{
    Binding, Captures, Code, Environment, EnvironmentNode, Group, GroupScope, Intrinsic, Key,
    Static, Value, bind, lookup,
};
use crate::lower::{
    EVALUATION_FUEL, FunctionLowering, GlobalKind, KeyPolicy, MAXIMUM_KEY_DEPTH, MAXIMUM_VARIANTS,
    Mode, operand_type, representation_type,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Destination {
    Return,
    Continue,
}

#[derive(Default)]
pub(crate) struct Join {
    incoming: Vec<(BlockId, Value)>,
}

impl<'l, 'm> FunctionLowering<'l, 'm> {
    pub(crate) fn finish(&mut self, value: Value, destination: Destination) -> Option<Value> {
        match destination {
            Destination::Return => {
                let result = self.builder.function.result;
                let value = self.materialize(&value, result);
                self.builder.terminate(Terminator::Return { value });
                None
            }
            Destination::Continue => Some(value),
        }
    }

    fn open(&self) -> bool {
        let block = &self.builder.function.blocks[self.builder.current.index()];
        matches!(block.terminator, Terminator::Pending)
    }

    pub(crate) fn arm(&mut self, join: &mut Join, result: Option<Value>) {
        if let Some(value) = result
            && self.open()
        {
            join.incoming.push((self.builder.current, value));
        }
    }

    pub(crate) fn close(&mut self, join: Join, destination: Destination) -> Option<Value> {
        if destination == Destination::Return {
            return None;
        }
        let mut types = join.incoming.iter().map(|(_, value)| self.natural_type(value));
        let first = types.next().unwrap_or(Type::Uniform);
        let join_type = if types.all(|other| other == first) { first } else { Type::Uniform };
        let (block, parameters) = self.builder.block(&[join_type]);
        for (predecessor, value) in join.incoming {
            self.builder.switch_to(predecessor);
            let value = self.materialize(&value, join_type);
            self.builder.terminate(Terminator::Jump { target: block, arguments: vec![value] });
        }
        self.builder.switch_to(block);
        Some(Value::Dynamic(parameters[0], join_type))
    }

    pub(crate) fn fail(&mut self, message: &'static str) {
        self.builder.terminate(Terminator::Fail { message: SmolStr::new_static(message) });
    }

    pub(crate) fn value(&mut self, code: Code, environment: &Environment) -> NativeResult<Value> {
        let value = self.expression(code, environment, Mode::Value, Destination::Continue)?;
        Ok(value.unwrap_or_else(|| Value::from_static(Static::Unit)))
    }

    fn run_expression(&mut self, code: Code, environment: &Environment) -> NativeResult<Value> {
        let value = self.expression(code, environment, Mode::Run, Destination::Continue)?;
        Ok(value.unwrap_or_else(|| Value::from_static(Static::Unit)))
    }

    pub(crate) fn bind_value(&mut self, value: Value, representation: Representation) -> Value {
        let target = representation_type(representation);
        match value {
            Value::Dynamic(variable, variable_type)
                if variable_type != target && target != Type::Uniform =>
            {
                Value::Dynamic(self.builder.convert(variable, target), target)
            }
            value => value,
        }
    }

    pub(crate) fn test(&mut self, condition: Variable, failure: BlockId) {
        let success = self.builder.empty_block();
        self.builder.terminate(Terminator::Branch { condition, then: success, otherwise: failure });
        self.builder.switch_to(success);
    }

    pub(crate) fn expression(
        &mut self,
        code: Code,
        environment: &Environment,
        mode: Mode,
        destination: Destination,
    ) -> NativeResult<Option<Value>> {
        let module = self.lowerer.module(code.module);
        let at = |expression| Code { module: code.module, expression };
        match &module.storage[code.expression].kind {
            ExpressionKind::IfThenElse { condition, then, else_ } => {
                let condition = self.value(at(*condition), environment)?;
                let condition = self.materialize(&condition, Type::Boolean);
                let then_block = self.builder.empty_block();
                let else_block = self.builder.empty_block();
                self.builder.terminate(Terminator::Branch {
                    condition,
                    then: then_block,
                    otherwise: else_block,
                });
                let mut join = Join::default();
                for (block, arm) in [(then_block, *then), (else_block, *else_)] {
                    self.builder.switch_to(block);
                    let result = self.expression(at(arm), environment, mode, destination)?;
                    self.arm(&mut join, result);
                }
                Ok(self.close(join, destination))
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                self.case(code.module, scrutinees, alternatives, environment, mode, destination)
            }
            ExpressionKind::Guarded { alternatives } => {
                let failure = self.builder.empty_block();
                let mut join = Join::default();
                self.guarded(
                    code.module,
                    alternatives,
                    environment,
                    mode,
                    destination,
                    failure,
                    &mut join,
                )?;
                self.builder.switch_to(failure);
                self.fail("guard failure");
                Ok(self.close(join, destination))
            }
            ExpressionKind::Let { recursive: false, bindings, body } => {
                let mut environment = Rc::clone(environment);
                for binding in bindings.iter() {
                    let binding_code = at(binding.expression);
                    self.lowerer.name_code(binding_code, &binding.parameter.name);
                    let value = self.value(binding_code, &environment)?;
                    let value = self.bind_value(value, binding.parameter.representation);
                    environment = bind(&environment, binding.parameter.id, value);
                }
                self.expression(at(*body), &environment, mode, destination)
            }
            ExpressionKind::Let { recursive: true, bindings, body } => {
                for binding in bindings.iter() {
                    self.lowerer.name_code(at(binding.expression), &binding.parameter.name);
                    self.lowerer.recursive.insert(at(binding.expression));
                }

                let environment = self.recursive_group(code, bindings, environment)?;
                self.expression(at(*body), &environment, mode, destination)
            }
            ExpressionKind::LetPattern { pattern, value, body } => {
                let value = self.value(at(*value), environment)?;
                let failure = self.builder.empty_block();
                let module_id = code.module;
                let scope = self.match_pattern(module_id, *pattern, value, environment, failure)?;
                let current = self.builder.current;
                self.builder.switch_to(failure);
                self.fail("pattern match failure");
                self.builder.switch_to(current);
                self.expression(at(*body), &scope, mode, destination)
            }
            ExpressionKind::Application { function, arguments, .. } if arguments.is_empty() => {
                let function = self.value(at(*function), environment)?;
                self.call_without_arguments(&function, mode, destination)
            }
            ExpressionKind::Application { function, arguments, .. } => {
                let mut head = *function;
                let mut spine = vec![arguments];
                loop {
                    let kind = &module.storage[head].kind;
                    let ExpressionKind::Application { function, arguments, .. } = kind else {
                        break;
                    };
                    if arguments.is_empty() {
                        break;
                    }
                    spine.push(arguments);
                    head = *function;
                }
                let function = self.value(at(head), environment)?;
                let count = spine.iter().map(|arguments| arguments.len()).sum();
                let arguments = spine.into_iter().rev().flat_map(|part| part.iter().copied());
                let arguments = arguments.map(at);
                let values = self.call_arguments(&function, arguments, count, environment)?;
                self.apply(&function, values, mode, destination)
            }
            ExpressionKind::UncurriedApplication { function, arguments, .. } => {
                let function = self.value(at(*function), environment)?;
                if arguments.is_empty() && mode == Mode::Value {
                    return self.apply(&function, Vec::new(), Mode::Run, destination);
                }

                if arguments.is_empty() {
                    let continuation = Destination::Continue;
                    let result = self.apply(&function, Vec::new(), Mode::Run, continuation)?;
                    let result = result.unwrap_or_else(|| Value::from_static(Static::Unit));
                    return self.run(&result, destination);
                }

                let count = arguments.len();
                let arguments = arguments.iter().copied().map(at);
                let values = self.call_arguments(&function, arguments, count, environment)?;
                self.apply(&function, values, mode, destination)
            }
            ExpressionKind::Effect { effect } => match mode {
                Mode::Value => {
                    let environment = Rc::clone(environment);
                    let thunk = Static::Thunk { code, environment, inline: true };
                    Ok(self.finish(Value::from_static(thunk), destination))
                }
                Mode::Run => self.effect(code.module, effect, environment, destination),
            },
            _ => {
                let value = self.simple(code, environment)?;
                match mode {
                    Mode::Value => Ok(self.finish(value, destination)),
                    Mode::Run => self.run(&value, destination),
                }
            }
        }
    }

    fn call_arguments(
        &mut self,
        function: &Value,
        arguments: impl Iterator<Item = Code>,
        count: usize,
        environment: &Environment,
    ) -> NativeResult<Vec<Value>> {
        let mut values = Vec::with_capacity(count);
        let mut split = false;
        for (position, code) in arguments.enumerate() {
            let storage = &self.lowerer.module(code.module).storage;
            if !split
                && let ExpressionKind::Construct { constructor, arguments } =
                    &storage[code.expression].kind
                && (1..=2).contains(&arguments.len())
            {
                let global = storage.constructor_global(*constructor).id;
                split = self.splits_product(function, count, position, global);
                values.push(self.constructor_value(
                    code.module,
                    global,
                    arguments,
                    environment,
                    split,
                )?);
            } else {
                values.push(self.value(code, environment)?);
            }
        }
        Ok(values)
    }

    fn splits_product(
        &self,
        function: &Value,
        count: usize,
        position: usize,
        expected: GlobalId,
    ) -> bool {
        let Value::Static(inner) = function else { return false };
        let Static::Function { code, bound, .. } = &**inner else { return false };
        if !self.lowerer.recursive.contains(code) {
            return false;
        }
        let (parameters, body) = self.lowerer.abstraction(*code);
        if parameters.len() != count + bound.len() {
            return false;
        }
        let storage = &self.lowerer.module(code.module).storage;
        let pattern = parameters[bound.len() + position];
        let parameter = match &storage[pattern].kind {
            PatternKind::Constructor { global, .. } => return global.id == expected,
            PatternKind::Named { parameter, pattern } => {
                return matches!(&storage[*pattern].kind, PatternKind::Constructor { global, .. } if global.id == expected)
                    && local_uses(storage, body, parameter.id) == 0;
            }
            PatternKind::Variable(parameter) => parameter,
            _ => return false,
        };
        let ExpressionKind::Case { scrutinees, alternatives } = &storage[body].kind else {
            return false;
        };
        let index = scrutinees.iter().position(|&expression| {
            matches!(&storage[expression].kind, ExpressionKind::Local { parameter: local } if local.id == parameter.id)
        });
        let Some(index) = index else { return false };
        let mut matched = false;
        for alternative in alternatives.iter() {
            match &storage[alternative.patterns[index]].kind {
                PatternKind::Constructor { global, .. } if global.id == expected => matched = true,
                PatternKind::Wildcard => {}
                _ => return false,
            }
        }
        matched && local_uses(storage, body, parameter.id) == 1
    }

    fn constructor_value(
        &mut self,
        module: u32,
        id: GlobalId,
        arguments: &[ExpressionId],
        environment: &Environment,
        split: bool,
    ) -> NativeResult<Value> {
        let global = self.lowerer.global_index(&id)?;
        let constructor = self.lowerer.global_value(global);
        if arguments.is_empty() {
            return Ok(constructor);
        }
        let mut fields = Vec::with_capacity(arguments.len());
        for &expression in arguments {
            fields.push(self.value(Code { module, expression }, environment)?);
        }
        let lossless = |field: &Value| {
            matches!(self.natural_type(field), Type::Int | Type::Boolean | Type::Char)
        };
        if split
            && matches!(self.lowerer.global(global).kind, GlobalKind::Constructor { .. })
            && fields.iter().all(lossless)
        {
            return Ok(Value::from_static(Static::Product { global, fields }));
        }
        let value = self.apply(&constructor, fields, Mode::Value, Destination::Continue)?;
        Ok(value.unwrap_or_else(|| Value::from_static(Static::Unit)))
    }

    fn simple(&mut self, code: Code, environment: &Environment) -> NativeResult<Value> {
        let module = self.lowerer.module(code.module);
        let at = |expression| Code { module: code.module, expression };
        let value = match &module.storage[code.expression].kind {
            ExpressionKind::Literal { literal } => match literal_value(literal) {
                Some(value) => value,
                None => return unsupported(format!("the literal {literal:?}")),
            },
            ExpressionKind::Local { parameter } => match lookup(environment, parameter.id) {
                Some(Binding::Value(value)) => match value {
                    Value::Static(inner) if let Static::Cell(cell) = *inner => {
                        self.read_cell(cell, parameter.representation)
                    }
                    value => value,
                },
                Some(Binding::Member { code, environment }) => {
                    self.member_value(code, &environment)?
                }
                None => unreachable!("invariant violated: the local {} is unbound", parameter.name),
            },
            ExpressionKind::Global { global } | ExpressionKind::Constructor { global } => {
                let index = self.lowerer.global_index(&global.id)?;
                self.lowerer.global_value(index)
            }
            ExpressionKind::Abstraction { .. } | ExpressionKind::UncurriedAbstraction { .. } => {
                Value::from_static(Static::Function {
                    code,
                    bound: Vec::new(),
                    environment: Rc::clone(environment),
                    inline: true,
                })
            }
            ExpressionKind::TrivialEvidence => {
                Value::from_static(Static::Record { fields: Vec::new(), origin: None })
            }
            ExpressionKind::Construct { constructor, arguments } => {
                let global = module.storage.constructor_global(*constructor);
                self.constructor_value(code.module, global.id, arguments, environment, false)?
            }
            ExpressionKind::Record { fields } => {
                let mut fuel = EVALUATION_FUEL;
                if let Some(value) = self.lowerer.evaluate(code, environment, &mut fuel) {
                    return Ok(value);
                }
                let mut values = Vec::with_capacity(fields.len());
                for field in fields.iter() {
                    let label = self.lowerer.label(&field.field.name);
                    let value = self.value(at(field.expression), environment)?;
                    values.push((label, value));
                }
                let labels = values.iter().map(|&(label, _)| label).collect();
                let shape = self.lowerer.shape(labels);
                let fields = values.iter().map(|(_, value)| self.materialize(value, Type::Uniform));
                let fields = fields.collect();
                let record = Instruction_Value::Record { shape, fields };
                let record = self.builder.emit(record, Type::Heap);
                Value::Dynamic(record, Type::Heap)
            }
            ExpressionKind::Project { record, field } => {
                let record = self.value(at(*record), environment)?;
                let label = self.lowerer.label(&field.name);
                if let Some(value) = project(&record, label) {
                    return Ok(value);
                }
                let record = self.materialize(&record, Type::Heap);
                let value = Instruction_Value::RecordGet { record, label };
                Value::Dynamic(self.builder.emit(value, Type::Uniform), Type::Uniform)
            }
            ExpressionKind::RecordUpdate { record, updates } => {
                let record = self.value(at(*record), environment)?;
                let record = self.materialize(&record, Type::Heap);
                let updated = self.record_update(code.module, record, updates, environment)?;
                Value::Dynamic(updated, Type::Heap)
            }
            ExpressionKind::Array { elements } => {
                let mut values = Vec::with_capacity(elements.len());
                for &element in elements.iter() {
                    let value = self.value(at(element), environment)?;
                    values.push(self.materialize(&value, Type::Uniform));
                }
                let array = Instruction_Value::Array { elements: values };
                let array = self.builder.emit(array, Type::Heap);
                Value::Dynamic(array, Type::Heap)
            }
            ExpressionKind::Index { value, index } => {
                let array = self.value(at(*value), environment)?;
                let array = self.materialize(&array, Type::Heap);
                let index = self.value(at(*index), environment)?;
                let index = self.materialize(&index, Type::Int);
                let element = Instruction_Value::ArrayIndex { array, index };
                Value::Dynamic(self.builder.emit(element, Type::Uniform), Type::Uniform)
            }
            ExpressionKind::Unary { operator, value } => {
                let (primitive, operand, result) = match operator {
                    UnaryOperator::BooleanNot => {
                        (Primitive::BooleanNot, Type::Boolean, Type::Boolean)
                    }
                    UnaryOperator::IntegerNegate => {
                        (Primitive::IntegerNegate, Type::Int, Type::Int)
                    }
                    UnaryOperator::IntegerComplement => {
                        (Primitive::IntegerComplement, Type::Int, Type::Int)
                    }
                    UnaryOperator::NumberNegate => {
                        (Primitive::NumberNegate, Type::Number, Type::Number)
                    }
                    UnaryOperator::ArrayLength => (Primitive::ArrayLength, Type::Heap, Type::Int),
                };
                let value = self.value(at(*value), environment)?;
                let value = self.materialize(&value, operand);
                let arguments = vec![value];
                let primitive = Instruction_Value::Primitive { operator: primitive, arguments };
                Value::Dynamic(self.builder.emit(primitive, result), result)
            }
            ExpressionKind::Binary { operator: BinaryOperator::BooleanAnd, left, right } => {
                return self.short_circuit(at(*left), at(*right), environment, true);
            }
            ExpressionKind::Binary { operator: BinaryOperator::BooleanOr, left, right } => {
                return self.short_circuit(at(*left), at(*right), environment, false);
            }
            ExpressionKind::Binary { operator, left, right } => {
                let (primitive, operand, result) = binary_primitive(*operator);
                let left = self.value(at(*left), environment)?;
                let left = self.materialize(&left, operand);
                let right = self.value(at(*right), environment)?;
                let right = self.materialize(&right, operand);
                let primitive = Instruction_Value::Primitive {
                    operator: primitive,
                    arguments: vec![left, right],
                };
                Value::Dynamic(self.builder.emit(primitive, result), result)
            }
            ExpressionKind::ArrayConcatenation { elements } => {
                let mut parts = Vec::new();
                let mut pending = Vec::new();
                for element in elements.iter() {
                    match *element {
                        ArrayElement::Value(element) => {
                            let value = self.value(at(element), environment)?;
                            pending.push(self.materialize(&value, Type::Uniform));
                        }
                        ArrayElement::Spread(element) => {
                            if !pending.is_empty() {
                                let elements = std::mem::take(&mut pending);
                                let array = Instruction_Value::Array { elements };
                                parts.push(self.builder.emit(array, Type::Heap));
                            }
                            let value = self.value(at(element), environment)?;
                            parts.push(self.materialize(&value, Type::Heap));
                        }
                    }
                }
                if !pending.is_empty() || parts.is_empty() {
                    let array = Instruction_Value::Array { elements: pending };
                    parts.push(self.builder.emit(array, Type::Heap));
                }

                let concatenate = self.lowerer.known_foreign("Data.Semigroup", "concatArray");
                let mut parts = parts.into_iter();
                let first = parts.next().expect("invariant violated: a concatenation has no parts");
                let array = parts.fold(first, |left, right| {
                    let arguments = vec![left, right];
                    let call = Instruction_Value::Foreign {
                        foreign: concatenate,
                        arguments,
                        cleanup: Cleanup::default(),
                    };
                    self.builder.emit(call, Type::Heap)
                });
                Value::Dynamic(array, Type::Heap)
            }
            ExpressionKind::SynthesizedEvidence { evidence } => {
                self.lowerer.synthesized_evidence(evidence)
            }
            ExpressionKind::StyleX(_) => {
                return unsupported("StyleX expressions");
            }
            ExpressionKind::Eff(_) => {
                return unsupported("Iris.Effect programs");
            }
            ExpressionKind::IfThenElse { .. }
            | ExpressionKind::Case { .. }
            | ExpressionKind::Guarded { .. }
            | ExpressionKind::Let { .. }
            | ExpressionKind::LetPattern { .. }
            | ExpressionKind::Application { .. }
            | ExpressionKind::UncurriedApplication { .. }
            | ExpressionKind::Effect { .. } => {
                unreachable!("invariant violated: a control expression reached simple lowering")
            }
        };
        Ok(value)
    }

    fn member_value(&mut self, code: Code, environment: &Environment) -> NativeResult<Value> {
        let mut fuel = self.lowerer.member_fuel(code);
        if let Some(value) = self.lowerer.member(code, environment, &mut fuel) {
            return Ok(value);
        }

        let module = self.lowerer.module(code.module);
        let ExpressionKind::Record { fields } = &module.storage[code.expression].kind else {
            return self.value(code, environment);
        };
        let mut values = Vec::with_capacity(fields.len());
        for field in fields.iter() {
            let label = self.lowerer.label(&field.field.name);
            let field = Code { module: code.module, expression: field.expression };
            values.push((label, self.member_value(field, environment)?));
        }
        Ok(Value::from_static(Static::Record { fields: values, origin: None }))
    }

    fn recursive_group(
        &mut self,
        code: Code,
        bindings: &[functional::tree::Binding],
        environment: &Environment,
    ) -> NativeResult<Environment> {
        let at = |expression| Code { module: code.module, expression };
        let locals = bindings.iter().map(|binding| binding.parameter.id).collect::<Vec<_>>();
        let members = bindings.iter().map(|binding| {
            let code = at(binding.expression);
            let computed = self.lowerer.computed_leaves(code, environment, &locals);
            GroupMember { binding, computed }
        });
        let mut members = members.collect::<Vec<_>>();

        let mut parent = Rc::clone(environment);
        let mut cells = Vec::<(&functional::tree::Binding, Variable)>::new();
        let computed = loop {
            let computed = members.iter().flat_map(|member| member.computed.iter());
            let computed = computed.map(|&expression| (expression, Type::Uniform));
            let computed = computed.collect::<Rc<[_]>>();
            let placeholders = computed.iter().map(|_| Variable(u32::MAX));
            let scope = GroupScope {
                computed: placeholders.collect(),
                group: member_group(code, &members, computed),
                parent: Rc::clone(&parent),
            };

            let first_cell = cells.iter().map(|(binding, _)| binding.source_order).min();
            let initialization = self.lowerer.initialization(scope, &members, first_cell);
            let Initialization { computed, suspended } = initialization;
            if suspended.is_empty() {
                break computed;
            }

            let (suspended, evaluated) = members
                .into_iter()
                .partition::<Vec<_>, _>(|member| suspended.contains(&member.binding.parameter.id));
            members = evaluated;
            for GroupMember { binding, .. } in suspended {
                let name = binding.parameter.name.encode_utf16().collect();
                let name = self.materialize(&Value::from_static(Static::String(name)), Type::Heap);
                let new = "iris_cell_new";
                let new = self.lowerer.runtime_foreign(new, &[Type::Heap], bitvec![0], Type::Heap);
                let cell = self.call_runtime(new, vec![name], Type::Heap);
                parent =
                    bind(&parent, binding.parameter.id, Value::from_static(Static::Cell(cell)));
                cells.push((binding, cell));
            }
        };

        let mut types = Vec::with_capacity(computed.len());
        let mut variables = Vec::with_capacity(computed.len());
        for expression in computed {
            let value = self.value(at(expression), environment)?;
            let field_type = self.natural_type(&value);
            types.push((expression, field_type));
            variables.push(self.materialize(&value, field_type));
        }
        let group = member_group(code, &members, types.into());
        let scope = GroupScope { group, parent, computed: variables.into() };
        let group = Rc::new(EnvironmentNode::Group(scope));

        for &(binding, cell) in &cells {
            let code = at(binding.expression);
            let suspension = Static::Suspension { code, environment: Rc::clone(&group) };
            let suspension = self.materialize(&Value::from_static(suspension), Type::Heap);
            let define = self.lowerer.runtime_foreign(
                "iris_cell_define",
                &[Type::Heap, Type::Heap],
                bitvec![0, 1],
                Type::Uniform,
            );
            self.call_runtime(define, vec![cell, suspension], Type::Uniform);
        }

        cells.sort_by_key(|(binding, _)| binding.source_order);
        let mut environment = group;
        for (binding, cell) in cells {
            let value = self.read_cell(cell, binding.parameter.representation);
            environment = bind(&environment, binding.parameter.id, value);
        }
        Ok(environment)
    }

    fn read_cell(&mut self, cell: Variable, representation: Representation) -> Value {
        let parameters = [Type::Heap];
        let read = "iris_cell_read";
        let read = self.lowerer.runtime_foreign(read, &parameters, bitvec![0], Type::Uniform);
        let value = self.call_runtime(read, vec![cell], Type::Uniform);
        self.bind_value(Value::Dynamic(value, Type::Uniform), representation)
    }

    fn call_runtime(
        &mut self,
        foreign: ForeignId,
        arguments: Vec<Variable>,
        result: Type,
    ) -> Variable {
        let call = Instruction_Value::Foreign { foreign, arguments, cleanup: Cleanup::default() };
        self.builder.emit(call, result)
    }

    fn short_circuit(
        &mut self,
        left: Code,
        right: Code,
        environment: &Environment,
        conjunction: bool,
    ) -> NativeResult<Value> {
        let left = self.value(left, environment)?;
        let condition = self.materialize(&left, Type::Boolean);
        let evaluate = self.builder.empty_block();
        let skip = self.builder.empty_block();
        let (then, otherwise) = if conjunction { (evaluate, skip) } else { (skip, evaluate) };
        self.builder.terminate(Terminator::Branch { condition, then, otherwise });
        let mut join = Join::default();
        self.builder.switch_to(evaluate);
        let right = self.value(right, environment)?;
        let right = self.materialize(&right, Type::Boolean);
        self.arm(&mut join, Some(Value::Dynamic(right, Type::Boolean)));
        self.builder.switch_to(skip);
        self.arm(&mut join, Some(Value::from_static(Static::Boolean(!conjunction))));
        let value = self.close(join, Destination::Continue);
        Ok(value.unwrap_or_else(|| Value::from_static(Static::Unit)))
    }

    fn record_update(
        &mut self,
        module: u32,
        record: Variable,
        updates: &[RecordUpdate],
        environment: &Environment,
    ) -> NativeResult<Variable> {
        let mut labels = Vec::with_capacity(updates.len());
        let mut values = Vec::with_capacity(updates.len());
        for update in updates {
            match update {
                RecordUpdate::Leaf { field, expression }
                | RecordUpdate::Write { field, expression } => {
                    labels.push(self.lowerer.label(&field.name));
                    let code = Code { module, expression: *expression };
                    let value = self.value(code, environment)?;
                    values.push(self.materialize(&value, Type::Uniform));
                }
                RecordUpdate::Branch { field, updates } => {
                    let label = self.lowerer.label(&field.name);
                    let inner = Instruction_Value::RecordGet { record, label };
                    let inner = self.builder.emit(inner, Type::Uniform);
                    let inner = self.builder.convert(inner, Type::Heap);
                    let updated = self.record_update(module, inner, updates, environment)?;
                    labels.push(label);
                    values.push(self.builder.convert(updated, Type::Uniform));
                }
            }
        }
        let update = Instruction_Value::RecordUpdate { record, labels, values };
        Ok(self.builder.emit(update, Type::Heap))
    }

    fn call_without_arguments(
        &mut self,
        function: &Value,
        mode: Mode,
        destination: Destination,
    ) -> NativeResult<Option<Value>> {
        if let Value::Static(inner) = function
            && let Static::Function { .. } = &**inner
        {
            return self.apply(function, Vec::new(), mode, destination);
        }

        let closure = self.materialize(function, Type::Heap);
        if let (Mode::Value, Destination::Return) = (mode, destination) {
            self.builder.terminate(Terminator::TailApply { closure, arguments: Vec::new() });
            return Ok(None);
        }

        let apply = Instruction_Value::Apply {
            closure,
            arguments: Vec::new(),
            cleanup: Cleanup::default(),
        };
        let result = Value::Dynamic(self.builder.emit(apply, Type::Uniform), Type::Uniform);
        match mode {
            Mode::Value => Ok(self.finish(result, destination)),
            Mode::Run => self.run(&result, destination),
        }
    }

    pub(crate) fn apply(
        &mut self,
        function: &Value,
        mut arguments: Vec<Value>,
        mode: Mode,
        destination: Destination,
    ) -> NativeResult<Option<Value>> {
        let inner = match function {
            Value::Dynamic(..) => {
                if arguments.is_empty() {
                    return match mode {
                        Mode::Value => Ok(self.finish(function.clone(), destination)),
                        Mode::Run => self.run(function, destination),
                    };
                }
                let closure = self.materialize(function, Type::Heap);
                let materialize = |argument: &Value| self.materialize(argument, Type::Uniform);
                let arguments = arguments.iter().map(materialize);
                let arguments = arguments.collect::<Vec<_>>();
                return match (mode, destination) {
                    (Mode::Value, Destination::Return) => {
                        self.builder.terminate(Terminator::TailApply { closure, arguments });
                        Ok(None)
                    }
                    (Mode::Value, Destination::Continue) => {
                        let apply = Instruction_Value::Apply {
                            closure,
                            arguments,
                            cleanup: Cleanup::default(),
                        };
                        Ok(Some(Value::Dynamic(
                            self.builder.emit(apply, Type::Uniform),
                            Type::Uniform,
                        )))
                    }
                    (Mode::Run, _) => {
                        let apply = Instruction_Value::Apply {
                            closure,
                            arguments,
                            cleanup: Cleanup::default(),
                        };
                        let variable = self.builder.emit(apply, Type::Uniform);
                        let result = Value::Dynamic(variable, Type::Uniform);
                        self.run(&result, destination)
                    }
                };
            }
            Value::Static(inner) => Rc::clone(inner),
        };
        match &*inner {
            Static::Function { code, bound, environment, inline } => {
                let (parameters, _) = self.lowerer.abstraction(*code);
                let needed = parameters.len() - bound.len();
                if arguments.len() < needed {
                    if mode == Mode::Run {
                        return unsupported("running a partially applied function");
                    }
                    let mut bound = bound.clone();
                    bound.extend(arguments);
                    let partial = Static::Function {
                        code: *code,
                        bound,
                        environment: Rc::clone(environment),
                        inline: *inline,
                    };
                    return Ok(self.finish(Value::from_static(partial), destination));
                }
                let rest = arguments.split_off(needed);
                let mut all = bound.clone();
                all.extend(arguments);
                if rest.is_empty() {
                    return self.saturate(*code, all, environment, *inline, mode, destination);
                }
                let result = self.saturate(
                    *code,
                    all,
                    environment,
                    *inline,
                    Mode::Value,
                    Destination::Continue,
                )?;
                let result = result.unwrap_or_else(|| Value::from_static(Static::Unit));
                self.apply(&result, rest, mode, destination)
            }
            Static::Foreign { global, bound } => {
                let signature = self.lowerer.foreign_signature(*global);
                let parameters = signature.parameters.len();
                let effect = signature.effect;
                let mut all = bound.clone();
                all.extend(arguments);
                if all.len() < parameters {
                    if mode == Mode::Run {
                        return unsupported("running a partially applied foreign function");
                    }
                    let partial = Static::Foreign { global: *global, bound: all };
                    return Ok(self.finish(Value::from_static(partial), destination));
                }
                let rest = all.split_off(parameters);
                if effect {
                    let action = Value::from_static(Static::ForeignEffect {
                        global: *global,
                        arguments: all,
                    });
                    if !rest.is_empty() {
                        return unsupported("applying an effect to arguments");
                    }
                    return match mode {
                        Mode::Value => Ok(self.finish(action, destination)),
                        Mode::Run => self.run(&action, destination),
                    };
                }
                let result = self.call_foreign(*global, &all);
                self.apply(&result, rest, mode, destination)
            }
            Static::Constructor { global, bound } => {
                let GlobalKind::Constructor { arity, tag } = self.lowerer.global(*global).kind
                else {
                    unreachable!("invariant violated: a constructor value names a non-constructor");
                };
                let mut all = bound.clone();
                all.extend(arguments);
                if all.len() < arity || arity == 0 && all.is_empty() {
                    let partial = Static::Constructor { global: *global, bound: all };
                    let partial = Value::from_static(partial);
                    return match mode {
                        Mode::Value => Ok(self.finish(partial, destination)),
                        Mode::Run => self.run(&partial, destination),
                    };
                }
                let rest = all.split_off(arity);
                let object = Value::Dynamic(self.construct(tag, &all), Type::Heap);
                self.apply(&object, rest, mode, destination)
            }
            Static::Intrinsic { intrinsic, bound } => {
                let mut all = bound.clone();
                all.extend(arguments);
                if all.len() < intrinsic.arity() {
                    let partial = Static::Intrinsic { intrinsic: *intrinsic, bound: all };
                    let partial = Value::from_static(partial);
                    return match mode {
                        Mode::Value => Ok(self.finish(partial, destination)),
                        Mode::Run => self.run(&partial, destination),
                    };
                }
                let rest = all.split_off(intrinsic.arity());
                if let (Intrinsic::RunEffect, [effect]) = (intrinsic, all.as_slice()) {
                    if rest.is_empty() && mode == Mode::Value {
                        return self.run(effect, destination);
                    }

                    let result = self.run(effect, Destination::Continue)?;
                    let result = result.unwrap_or_else(|| Value::from_static(Static::Unit));
                    return self.apply(&result, rest, mode, destination);
                }

                let result = match saturate_intrinsic(*intrinsic, all.clone()) {
                    Some(result) => result,
                    None => self.dynamic_intrinsic(*intrinsic, &all),
                };
                self.apply(&result, rest, mode, destination)
            }
            Static::Caf(_) => {
                let variable = self.materialize(function, Type::Uniform);
                self.apply(&Value::Dynamic(variable, Type::Uniform), arguments, mode, destination)
            }
            _ => {
                if arguments.is_empty() {
                    return match mode {
                        Mode::Value => Ok(self.finish(function.clone(), destination)),
                        Mode::Run => self.run(function, destination),
                    };
                }
                unsupported("applying a value that is not a function")
            }
        }
    }

    fn saturate(
        &mut self,
        code: Code,
        mut arguments: Vec<Value>,
        environment: &Environment,
        inline: bool,
        mode: Mode,
        destination: Destination,
    ) -> NativeResult<Option<Value>> {
        let mut fuel = EVALUATION_FUEL;
        let result = self.lowerer.evaluate_body(code, &arguments, environment, inline, &mut fuel);
        if let Some(result) = result {
            return match mode {
                Mode::Value => Ok(self.finish(result, destination)),
                Mode::Run => self.run(&result, destination),
            };
        }

        let (parameters, _) = self.lowerer.abstraction(code);
        let parameters = parameters.to_vec();
        let module = self.lowerer.module(code.module);
        for (pattern, argument) in parameters.iter().zip(arguments.iter_mut()) {
            let kind = &module.storage[*pattern].kind;
            if let functional::tree::PatternKind::Variable(parameter) = kind {
                *argument = self.bind_value(argument.clone(), parameter.representation);
            }
        }

        let function = Value::from_static(Static::Function {
            code,
            bound: arguments,
            environment: Rc::clone(environment),
            inline,
        });
        if self.fuse_entry
            && destination == Destination::Return
            && self.lowerer.claim_fused_variant(code)
        {
            self.fuse_entry = false;
            self.enter(&function, mode)?;
            return Ok(None);
        }

        let mut captures = Captures::default();
        let policy = KeyPolicy::Worker { depth: 1, records: true };
        let key = self.top_key(&function, policy, &mut captures);
        let generic = !self.lowerer.workers.contains_key(&(key.clone(), mode))
            && self.lowerer.variants(code) >= MAXIMUM_VARIANTS;
        let key = if generic {
            captures = Captures::default();
            self.top_key(
                &function,
                KeyPolicy::Worker { depth: MAXIMUM_KEY_DEPTH + 1, records: false },
                &mut captures,
            )
        } else {
            key
        };
        let worker = self.lowerer.worker(key, mode);
        Ok(self.call(worker, captures.variables, destination))
    }

    pub(crate) fn top_key(
        &mut self,
        value: &Value,
        policy: KeyPolicy,
        captures: &mut Captures,
    ) -> Key {
        let Value::Static(inner) = value else {
            unreachable!("invariant violated: a worker key for a dynamic value");
        };
        let key = match &**inner {
            Static::Function { code, bound, environment, inline } => {
                let mut keys = Vec::with_capacity(bound.len());
                for value in bound {
                    keys.push(self.key(value, policy, captures));
                }
                let environment = self.environment_key(*code, environment, policy, captures);
                let keys = keys.into_iter().collect::<Option<Vec<_>>>();
                keys.zip(environment).map(|(bound, environment)| Key::Function {
                    code: *code,
                    bound,
                    environment,
                    inline: *inline,
                })
            }
            Static::Thunk { code, environment, inline } => {
                let environment = self.environment_key(*code, environment, policy, captures);
                environment.map(|environment| Key::Thunk {
                    code: *code,
                    environment,
                    inline: *inline,
                })
            }
            _ => self.key(value, policy, captures),
        };
        key.unwrap_or_else(|| unreachable!("invariant violated: a worker key has no static shape"))
    }

    fn call(
        &mut self,
        function: crate::ir::FunctionId,
        arguments: Vec<Variable>,
        destination: Destination,
    ) -> Option<Value> {
        match destination {
            Destination::Return => {
                self.builder.terminate(Terminator::TailCall { function, arguments });
                None
            }
            Destination::Continue => {
                let call =
                    Instruction_Value::Call { function, arguments, cleanup: Cleanup::default() };
                Some(Value::Dynamic(self.builder.emit(call, Type::Uniform), Type::Uniform))
            }
        }
    }

    fn dynamic_intrinsic(&mut self, intrinsic: Intrinsic, arguments: &[Value]) -> Value {
        match (intrinsic, arguments) {
            (Intrinsic::Primitive { operator, operand, result }, [left, right]) => {
                let left = self.materialize(left, operand);
                let right = self.materialize(right, operand);
                let arguments = vec![left, right];
                let primitive = Instruction_Value::Primitive { operator, arguments };
                Value::Dynamic(self.builder.emit(primitive, result), result)
            }
            (Intrinsic::Ordering(operand), [less, equal, greater, left, right]) => {
                let operand_type = operand_type(operand);
                let left = self.materialize(left, operand_type);
                let right = self.materialize(right, operand_type);
                let mut join = Join::default();
                let less_than = Primitive::Compare { operand, comparison: Comparison::LessThan };
                let less_than = Instruction_Value::Primitive {
                    operator: less_than,
                    arguments: vec![left, right],
                };
                let condition = self.builder.emit(less_than, Type::Boolean);
                let then = self.builder.empty_block();
                let otherwise = self.builder.empty_block();
                self.builder.terminate(Terminator::Branch { condition, then, otherwise });

                self.builder.switch_to(then);
                self.arm(&mut join, Some(less.clone()));

                self.builder.switch_to(otherwise);
                let equal_to = Primitive::Compare { operand, comparison: Comparison::Equal };
                let equal_to = Instruction_Value::Primitive {
                    operator: equal_to,
                    arguments: vec![left, right],
                };
                let condition = self.builder.emit(equal_to, Type::Boolean);
                let then = self.builder.empty_block();
                let otherwise = self.builder.empty_block();
                self.builder.terminate(Terminator::Branch { condition, then, otherwise });
                self.builder.switch_to(then);
                self.arm(&mut join, Some(equal.clone()));
                self.builder.switch_to(otherwise);
                self.arm(&mut join, Some(greater.clone()));

                let value = self.close(join, Destination::Continue);
                value.unwrap_or_else(|| {
                    unreachable!("invariant violated: an ordering join produced no value")
                })
            }
            _ => unreachable!("invariant violated: a dynamic intrinsic has the wrong operands"),
        }
    }

    fn call_foreign(&mut self, global: super::value::GlobalIndex, arguments: &[Value]) -> Value {
        let foreign = self.lowerer.foreign(global);
        let declaration = &self.lowerer.program.foreigns[foreign.index()];
        let parameters = declaration.parameters.clone();
        let result = declaration.result;
        let arguments = arguments.iter().zip(parameters);
        let arguments = arguments.map(|(value, parameter)| self.materialize(value, parameter));
        let arguments = arguments.collect();
        let call = Instruction_Value::Foreign { foreign, arguments, cleanup: Cleanup::default() };
        Value::Dynamic(self.builder.emit(call, result), result)
    }

    pub(crate) fn enter(&mut self, value: &Value, mode: Mode) -> NativeResult<()> {
        let Value::Static(inner) = value else {
            unreachable!("invariant violated: a worker entered a dynamic value");
        };
        match &**inner {
            Static::Function { code, bound, environment, .. } => {
                let (parameters, body) = self.lowerer.abstraction(*code);
                let parameters = parameters.to_vec();
                let failure = self.builder.empty_block();
                let mut environment = Rc::clone(environment);
                for (pattern, argument) in parameters.iter().zip(bound) {
                    environment = self.match_pattern(
                        code.module,
                        *pattern,
                        argument.clone(),
                        &environment,
                        failure,
                    )?;
                }
                let current = self.builder.current;
                self.builder.switch_to(failure);
                self.fail("pattern match failure");
                self.builder.switch_to(current);
                let body = Code { module: code.module, expression: body };
                self.expression(body, &environment, mode, Destination::Return)?;
            }
            Static::Thunk { code, environment, .. } => {
                self.expression(*code, environment, Mode::Run, Destination::Return)?;
            }
            _ => unreachable!("invariant violated: a worker entered a value without code"),
        }
        Ok(())
    }

    pub(crate) fn run(
        &mut self,
        value: &Value,
        destination: Destination,
    ) -> NativeResult<Option<Value>> {
        let inner = match value {
            Value::Dynamic(..) => {
                let closure = self.materialize(value, Type::Heap);
                return match destination {
                    Destination::Return => {
                        self.builder
                            .terminate(Terminator::TailApply { closure, arguments: Vec::new() });
                        Ok(None)
                    }
                    Destination::Continue => {
                        let apply = Instruction_Value::Apply {
                            closure,
                            arguments: Vec::new(),
                            cleanup: Cleanup::default(),
                        };
                        Ok(Some(Value::Dynamic(
                            self.builder.emit(apply, Type::Uniform),
                            Type::Uniform,
                        )))
                    }
                };
            }
            Value::Static(inner) => Rc::clone(inner),
        };
        match &*inner {
            Static::Thunk { code, environment, inline: true }
                if self.inlined_thunks.insert(*code) =>
            {
                self.expression(*code, environment, Mode::Run, destination)
            }
            Static::Thunk { code, .. }
                if self.fuse_entry
                    && destination == Destination::Return
                    && self.lowerer.claim_fused_variant(*code) =>
            {
                self.fuse_entry = false;
                self.enter(value, Mode::Run)?;
                Ok(None)
            }
            Static::Thunk { .. } => {
                let mut captures = Captures::default();
                let policy = KeyPolicy::Worker { depth: 1, records: true };
                let key = self.top_key(value, policy, &mut captures);
                let worker = self.lowerer.worker(key, Mode::Run);
                Ok(self.call(worker, captures.variables, destination))
            }
            Static::ForeignEffect { global, arguments } => {
                let result = self.call_foreign(*global, arguments);
                Ok(self.finish(result, destination))
            }
            Static::PureEffect { value } => Ok(self.finish(value.clone(), destination)),
            Static::BindEffect { action, continuation } => {
                let result = self.run(action, Destination::Continue)?;
                let result = result.unwrap_or_else(|| Value::from_static(Static::Unit));
                self.apply(continuation, vec![result], Mode::Run, destination)
            }
            Static::MapEffect { function, action } => {
                let result = self.run(action, Destination::Continue)?;
                let result = result.unwrap_or_else(|| Value::from_static(Static::Unit));
                self.apply(function, vec![result], Mode::Value, destination)
            }
            Static::Suspension { code, environment } => {
                self.expression(*code, environment, Mode::Value, destination)
            }
            Static::Function { code, bound, .. } => {
                let (parameters, _) = self.lowerer.abstraction(*code);
                if parameters.len() != bound.len() {
                    return unsupported("running a function that expects arguments");
                }
                self.apply(value, Vec::new(), Mode::Value, destination)
            }
            Static::Caf(_) => {
                let variable = self.materialize(value, Type::Uniform);
                self.run(&Value::Dynamic(variable, Type::Uniform), destination)
            }
            _ => unsupported("running a value that is not an effect"),
        }
    }

    fn effect(
        &mut self,
        module: u32,
        effect: &EffectExpression,
        environment: &Environment,
        destination: Destination,
    ) -> NativeResult<Option<Value>> {
        let at = |expression| Code { module, expression };
        match effect {
            EffectExpression::Pure(value) => {
                let value = self.value(at(*value), environment)?;
                Ok(self.finish(value, destination))
            }
            EffectExpression::Bind { action, parameter, body } => {
                let result = self.run_expression(at(*action), environment)?;
                let result = self.bind_value(result, parameter.representation);
                let environment = bind(environment, parameter.id, result);
                self.expression(at(*body), &environment, Mode::Run, destination)
            }
            EffectExpression::Map { function, action } => {
                let result = self.run_expression(at(*action), environment)?;
                let function = self.value(at(*function), environment)?;
                self.apply(&function, vec![result], Mode::Value, destination)
            }
            EffectExpression::Apply { function_action, argument_action } => {
                let function = self.run_expression(at(*function_action), environment)?;
                let argument = self.run_expression(at(*argument_action), environment)?;
                self.apply(&function, vec![argument], Mode::Value, destination)
            }
            EffectExpression::ReferenceNew(value) => {
                let value = self.value(at(*value), environment)?;
                let value = self.materialize(&value, Type::Uniform);
                let reference = Instruction_Value::ReferenceNew { value };
                let reference = self.builder.emit(reference, Type::Uniform);
                Ok(self.finish(Value::Dynamic(reference, Type::Uniform), destination))
            }
            EffectExpression::ReferenceRead(reference) => {
                let reference = self.value(at(*reference), environment)?;
                let reference = self.materialize(&reference, Type::Heap);
                let value = self
                    .builder
                    .emit(Instruction_Value::ReferenceRead { reference }, Type::Uniform);
                Ok(self.finish(Value::Dynamic(value, Type::Uniform), destination))
            }
            EffectExpression::ReferenceWrite { reference, value } => {
                let written = self.reference_write(at(*reference), at(*value), environment)?;
                Ok(self.finish(Value::Dynamic(written, Type::Uniform), destination))
            }
            EffectExpression::UncurriedApplication { function, arguments } => {
                let function = self.value(at(*function), environment)?;
                let mut values = Vec::with_capacity(arguments.len());
                for &argument in arguments.iter() {
                    values.push(self.value(at(argument), environment)?);
                }
                self.apply(&function, values, Mode::Value, destination)
            }
            EffectExpression::Statement { statement, unit } => {
                self.statement(module, statement, environment)?;
                self.expression(at(*unit), environment, Mode::Value, destination)
            }
        }
    }

    fn reference_write(
        &mut self,
        reference: Code,
        value: Code,
        environment: &Environment,
    ) -> NativeResult<Variable> {
        let reference = self.value(reference, environment)?;
        let reference = self.materialize(&reference, Type::Heap);
        let value = self.value(value, environment)?;
        let value = self.materialize(&value, Type::Uniform);
        self.builder.instruction(Instruction::ReferenceWrite { reference, value });
        Ok(value)
    }

    fn statement(
        &mut self,
        module: u32,
        statement: &EffectStatement,
        environment: &Environment,
    ) -> NativeResult<()> {
        let at = |expression| Code { module, expression };
        match statement {
            EffectStatement::ReferenceWrite { reference, value } => {
                self.reference_write(at(*reference), at(*value), environment)?;
                Ok(())
            }
            EffectStatement::When { condition, action } => {
                let condition = self.value(at(*condition), environment)?;
                let condition = self.materialize(&condition, Type::Boolean);
                let then = self.builder.empty_block();
                let otherwise = self.builder.empty_block();
                let (after, _) = self.builder.block(&[]);
                self.builder.terminate(Terminator::Branch { condition, then, otherwise });
                self.builder.switch_to(then);
                self.run_expression(at(*action), environment)?;
                self.jump(after, Vec::new());
                self.builder.switch_to(otherwise);
                self.jump(after, Vec::new());
                self.builder.switch_to(after);
                Ok(())
            }
            EffectStatement::Loop(EffectLoop::Range { start, end, body }) => {
                let start = self.value(at(*start), environment)?;
                let start = self.materialize(&start, Type::Int);
                let end = self.value(at(*end), environment)?;
                let end = self.materialize(&end, Type::Int);
                let function = self.value(at(*body), environment)?;
                self.counted_loop(start, end, |lowering, index| {
                    lowering.apply(
                        &function,
                        vec![Value::Dynamic(index, Type::Int)],
                        Mode::Run,
                        Destination::Continue,
                    )?;
                    Ok(())
                })
            }
            EffectStatement::Loop(EffectLoop::Each { array, body }) => {
                let array = self.value(at(*array), environment)?;
                let array = self.materialize(&array, Type::Heap);
                let length = Instruction_Value::Primitive {
                    operator: Primitive::ArrayLength,
                    arguments: vec![array],
                };
                let length = self.builder.emit(length, Type::Int);
                let start = self.builder.emit(Instruction_Value::Integer(0), Type::Int);
                let function = self.value(at(*body), environment)?;
                self.counted_loop(start, length, |lowering, index| {
                    let element = Instruction_Value::ArrayIndex { array, index };
                    let element = lowering.builder.emit(element, Type::Uniform);
                    let element = Value::Dynamic(element, Type::Uniform);
                    lowering.apply(&function, vec![element], Mode::Run, Destination::Continue)?;
                    Ok(())
                })
            }
            EffectStatement::Loop(EffectLoop::Traverse { array, function }) => {
                let array = self.value(at(*array), environment)?;
                let array = self.materialize(&array, Type::Heap);
                let length = Instruction_Value::Primitive {
                    operator: Primitive::ArrayLength,
                    arguments: vec![array],
                };
                let length = self.builder.emit(length, Type::Int);
                let start = self.builder.emit(Instruction_Value::Integer(0), Type::Int);
                let Some(function) = function else {
                    return self.counted_loop(start, length, |lowering, index| {
                        let action = Instruction_Value::ArrayIndex { array, index };
                        let action = lowering.builder.emit(action, Type::Uniform);
                        lowering
                            .run(&Value::Dynamic(action, Type::Uniform), Destination::Continue)?;
                        Ok(())
                    });
                };
                let function = self.value(at(*function), environment)?;
                let empty = self.builder.emit(Instruction_Value::Unit, Type::Uniform);
                let actions = Instruction_Value::ReferenceNew { value: empty };
                let actions = self.builder.emit(actions, Type::Uniform);
                let actions = self.builder.convert(actions, Type::Heap);
                let one = self.builder.emit(Instruction_Value::Integer(1), Type::Int);
                let last = Instruction_Value::Primitive {
                    operator: Primitive::IntegerSubtract,
                    arguments: vec![length, one],
                };
                let last = self.builder.emit(last, Type::Int);
                self.counted_loop(start, length, |lowering, index| {
                    let position = Instruction_Value::Primitive {
                        operator: Primitive::IntegerSubtract,
                        arguments: vec![last, index],
                    };
                    let position = lowering.builder.emit(position, Type::Int);
                    let element = Instruction_Value::ArrayIndex { array, index: position };
                    let element = lowering.builder.emit(element, Type::Uniform);
                    let element = Value::Dynamic(element, Type::Uniform);
                    let action = lowering.apply(
                        &function,
                        vec![element],
                        Mode::Value,
                        Destination::Continue,
                    )?;
                    let action = action.unwrap_or_else(|| Value::from_static(Static::Unit));
                    let action = lowering.materialize(&action, Type::Uniform);
                    let rest = Instruction_Value::ReferenceRead { reference: actions };
                    let rest = lowering.builder.emit(rest, Type::Uniform);
                    let cell = Instruction_Value::Construct {
                        tag: 0,
                        fields: vec![action, rest],
                        token: None,
                    };
                    let cell = lowering.builder.emit(cell, Type::Heap);
                    let cell = lowering.builder.convert(cell, Type::Uniform);
                    let write = Instruction::ReferenceWrite { reference: actions, value: cell };
                    lowering.builder.instruction(write);
                    Ok(())
                })?;
                let start = self.builder.emit(Instruction_Value::Integer(0), Type::Int);
                self.counted_loop(start, length, |lowering, _| {
                    let cell = Instruction_Value::ReferenceRead { reference: actions };
                    let cell = lowering.builder.emit(cell, Type::Uniform);
                    let cell = lowering.builder.convert(cell, Type::Heap);
                    let action = Instruction_Value::Field { object: cell, index: 0, fields: 2 };
                    let action = lowering.builder.emit(action, Type::Uniform);
                    let rest = Instruction_Value::Field { object: cell, index: 1, fields: 2 };
                    let rest = lowering.builder.emit(rest, Type::Uniform);
                    let write = Instruction::ReferenceWrite { reference: actions, value: rest };
                    lowering.builder.instruction(write);
                    lowering.run(&Value::Dynamic(action, Type::Uniform), Destination::Continue)?;
                    Ok(())
                })
            }
            EffectStatement::Loop(EffectLoop::While { condition, body }) => {
                let (header, _) = self.builder.block(&[]);
                self.jump(header, Vec::new());
                self.builder.switch_to(header);
                let condition = self.run_expression(at(*condition), environment)?;
                let condition = self.materialize(&condition, Type::Boolean);
                let iteration = self.builder.empty_block();
                let exit = self.builder.empty_block();
                self.builder.terminate(Terminator::Branch {
                    condition,
                    then: iteration,
                    otherwise: exit,
                });
                self.builder.switch_to(iteration);
                self.run_expression(at(*body), environment)?;
                self.jump(header, Vec::new());
                self.builder.switch_to(exit);
                Ok(())
            }
            EffectStatement::Loop(EffectLoop::Until { condition }) => {
                let (header, _) = self.builder.block(&[]);
                self.jump(header, Vec::new());
                self.builder.switch_to(header);
                let condition = self.run_expression(at(*condition), environment)?;
                let condition = self.materialize(&condition, Type::Boolean);
                let again = self.builder.empty_block();
                let exit = self.builder.empty_block();
                self.builder.terminate(Terminator::Branch {
                    condition,
                    then: exit,
                    otherwise: again,
                });
                self.builder.switch_to(again);
                self.jump(header, Vec::new());
                self.builder.switch_to(exit);
                Ok(())
            }
        }
    }

    fn counted_loop<B>(&mut self, start: Variable, end: Variable, mut body: B) -> NativeResult<()>
    where
        B: FnMut(&mut FunctionLowering<'l, 'm>, Variable) -> NativeResult<()>,
    {
        let (header, parameters) = self.builder.block(&[Type::Int]);
        let index = parameters[0];
        self.jump(header, vec![start]);
        self.builder.switch_to(header);
        let operand = Operand::Integer;
        let comparison = Primitive::Compare { operand, comparison: Comparison::LessThan };
        let arguments = vec![index, end];
        let condition = Instruction_Value::Primitive { operator: comparison, arguments };
        let condition = self.builder.emit(condition, Type::Boolean);
        let iteration = self.builder.empty_block();
        let exit = self.builder.empty_block();
        self.builder.terminate(Terminator::Branch { condition, then: iteration, otherwise: exit });
        self.builder.switch_to(iteration);
        body(self, index)?;
        let one = self.builder.emit(Instruction_Value::Integer(1), Type::Int);
        let next = Instruction_Value::Primitive {
            operator: Primitive::IntegerAdd,
            arguments: vec![index, one],
        };
        let next = self.builder.emit(next, Type::Int);
        self.jump(header, vec![next]);
        self.builder.switch_to(exit);
        Ok(())
    }

    fn jump(&mut self, target: BlockId, arguments: Vec<Variable>) {
        if self.open() {
            self.builder.terminate(Terminator::Jump { target, arguments });
        }
    }
}

fn member_group(
    code: Code,
    members: &[GroupMember<'_>],
    computed: Rc<[(ExpressionId, Type)]>,
) -> Group {
    let members = members.iter().map(|member| {
        let GroupMember { binding, .. } = member;
        (binding.parameter.id, binding.expression)
    });
    Group { code, members: members.collect(), computed }
}

fn binary_primitive(operator: BinaryOperator) -> (Primitive, Type, Type) {
    match operator {
        BinaryOperator::IntegerAdd => (Primitive::IntegerAdd, Type::Int, Type::Int),
        BinaryOperator::IntegerSubtract => (Primitive::IntegerSubtract, Type::Int, Type::Int),
        BinaryOperator::IntegerMultiply => (Primitive::IntegerMultiply, Type::Int, Type::Int),
        BinaryOperator::IntegerDivide => (Primitive::IntegerDivide, Type::Int, Type::Int),
        BinaryOperator::IntegerModulo => (Primitive::IntegerModulo, Type::Int, Type::Int),
        BinaryOperator::IntegerAnd => (Primitive::IntegerAnd, Type::Int, Type::Int),
        BinaryOperator::IntegerOr => (Primitive::IntegerOr, Type::Int, Type::Int),
        BinaryOperator::IntegerXor => (Primitive::IntegerXor, Type::Int, Type::Int),
        BinaryOperator::IntegerShiftLeft => (Primitive::IntegerShiftLeft, Type::Int, Type::Int),
        BinaryOperator::IntegerShiftRight => (Primitive::IntegerShiftRight, Type::Int, Type::Int),
        BinaryOperator::IntegerZeroFillShiftRight => {
            (Primitive::IntegerZeroFillShiftRight, Type::Int, Type::Int)
        }
        BinaryOperator::NumberAdd => (Primitive::NumberAdd, Type::Number, Type::Number),
        BinaryOperator::NumberSubtract => (Primitive::NumberSubtract, Type::Number, Type::Number),
        BinaryOperator::NumberMultiply => (Primitive::NumberMultiply, Type::Number, Type::Number),
        BinaryOperator::NumberDivide => (Primitive::NumberDivide, Type::Number, Type::Number),
        BinaryOperator::StringAppend => (Primitive::StringAppend, Type::Heap, Type::Heap),
        BinaryOperator::Comparison { operand, comparison } => {
            let (operand, operand_type) = match operand {
                PrimitiveType::Boolean => (Operand::Boolean, Type::Boolean),
                PrimitiveType::Integer => (Operand::Integer, Type::Int),
                PrimitiveType::Number => (Operand::Number, Type::Number),
                PrimitiveType::Char => (Operand::Char, Type::Char),
                PrimitiveType::String => (Operand::String, Type::Heap),
            };
            let comparison = match comparison {
                FunctionalComparison::Equal => Comparison::Equal,
                FunctionalComparison::NotEqual => Comparison::NotEqual,
                FunctionalComparison::LessThan => Comparison::LessThan,
                FunctionalComparison::LessThanOrEqual => Comparison::LessThanOrEqual,
                FunctionalComparison::GreaterThan => Comparison::GreaterThan,
                FunctionalComparison::GreaterThanOrEqual => Comparison::GreaterThanOrEqual,
            };
            (Primitive::Compare { operand, comparison }, operand_type, Type::Boolean)
        }
        BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr => {
            unreachable!("invariant violated: short-circuit operators reached primitive lowering")
        }
    }
}
