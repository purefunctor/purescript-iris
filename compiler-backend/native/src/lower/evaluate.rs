use std::rc::Rc;

use functional::tree::{
    BinaryOperator, ExpressionId, ExpressionKind, Guard, Literal, LocalId, Module, PatternId,
    PatternKind,
};

use crate::lower::expression::binary_primitive;
use crate::lower::value::{
    Binding, Code, Environment, EnvironmentNode, Group, GroupScope, Intrinsic, Origin, Static,
    Value, bind, lookup, lookup_group,
};
use crate::lower::{EVALUATION_FUEL, GlobalKind, Lowerer};

fn primitive_function(module: &Module, code: Code) -> Option<Intrinsic> {
    let storage = &module.storage;
    let ExpressionKind::Abstraction { parameters, body, implicit: false } =
        &storage[code.expression].kind
    else {
        return None;
    };
    let &[first, second] = parameters.as_ref() else { return None };
    let ExpressionKind::Binary { operator, left, right } = storage[*body].kind else {
        return None;
    };

    if matches!(operator, BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr) {
        return None;
    }

    for (pattern, argument) in [(first, left), (second, right)] {
        let PatternKind::Variable(binder) = &storage[pattern].kind else { return None };
        let ExpressionKind::Local { parameter } = &storage[argument].kind else { return None };
        if parameter.id != binder.id {
            return None;
        }
    }

    let (operator, operand, result) = binary_primitive(operator);
    Some(Intrinsic::Primitive { operator, operand, result })
}

pub fn function_value(module: &Module, code: Code, environment: &Environment) -> Value {
    let bound = Vec::new();
    if let Some(intrinsic) = primitive_function(module, code) {
        return Value::from_static(Static::Intrinsic { intrinsic, bound });
    }

    let environment = Rc::clone(environment);
    Value::from_static(Static::Function { code, bound, environment, inline: true })
}

impl Lowerer<'_> {
    pub(crate) fn abstraction(&self, code: Code) -> (&[PatternId], ExpressionId) {
        let module = self.module(code.module);
        match &module.storage[code.expression].kind {
            ExpressionKind::Abstraction { parameters, body, .. }
            | ExpressionKind::UncurriedAbstraction { parameters, body } => (parameters, *body),
            _ => unreachable!("invariant violated: a function value has no abstraction"),
        }
    }

    pub(crate) fn evaluate(
        &mut self,
        code: Code,
        environment: &Environment,
        fuel: &mut u32,
    ) -> Option<Value> {
        if *fuel == 0 {
            return None;
        }
        *fuel -= 1;

        let module = self.module(code.module);
        let at = |expression| Code { module: code.module, expression };
        match &module.storage[code.expression].kind {
            ExpressionKind::Literal { literal } => literal_value(literal),
            ExpressionKind::Local { parameter } => match lookup(environment, parameter.id)? {
                Binding::Value(Value::Static(inner)) if matches!(*inner, Static::Cell(_)) => None,
                Binding::Value(value) => Some(value),
                Binding::Member { code, environment } => {
                    self.record_read(code);
                    self.member(code, &environment, fuel)
                }
            },
            ExpressionKind::Global { global } => {
                let index = self.global_index(&global.id).ok()?;
                Some(self.global_value(index))
            }
            ExpressionKind::Construct { constructor, arguments } if arguments.is_empty() => {
                let global = module.storage.constructor_global(*constructor);
                let index = self.global_index(&global.id).ok()?;
                Some(self.global_value(index))
            }
            ExpressionKind::Constructor { global } => {
                let index = self.global_index(&global.id).ok()?;
                Some(self.global_value(index))
            }
            ExpressionKind::Abstraction { .. } | ExpressionKind::UncurriedAbstraction { .. } => {
                Some(function_value(module, code, environment))
            }
            ExpressionKind::Effect { .. } => Some(Value::from_static(Static::Thunk {
                code,
                environment: Rc::clone(environment),
                inline: true,
            })),
            ExpressionKind::Record { fields } => {
                let mut values = Vec::with_capacity(fields.len());
                for field in fields.iter() {
                    let value = self.evaluate(at(field.expression), environment, fuel)?;
                    if !self.is_closed(&value, &mut Vec::new()) {
                        return None;
                    }
                    values.push((self.label(&field.field.name), value));
                }
                Some(Value::from_static(Static::Record { fields: values, origin: None }))
            }
            ExpressionKind::Project { record, field } => {
                let record = self.evaluate(at(*record), environment, fuel)?;
                let label = self.label(&field.name);
                project(&record, label)
            }
            ExpressionKind::UncurriedApplication { arguments, .. } if arguments.is_empty() => None,
            ExpressionKind::Application { function, arguments, .. } if arguments.is_empty() => {
                let function = self.evaluate(at(*function), environment, fuel)?;
                self.call_static(&function, fuel)
            }
            ExpressionKind::Application { function, arguments, .. }
            | ExpressionKind::UncurriedApplication { function, arguments, .. } => {
                let function = self.evaluate(at(*function), environment, fuel)?;
                let mut values = Vec::with_capacity(arguments.len());
                for &argument in arguments.iter() {
                    values.push(self.evaluate(at(argument), environment, fuel)?);
                }
                self.apply_static(&function, values, fuel)
            }
            ExpressionKind::Let { recursive: false, bindings, body } => {
                let mut environment = Rc::clone(environment);
                for binding in bindings.iter() {
                    let value = self.evaluate(at(binding.expression), &environment, fuel)?;
                    environment = bind(&environment, binding.parameter.id, value);
                }
                self.evaluate(at(*body), &environment, fuel)
            }
            ExpressionKind::Let { recursive: true, bindings, body } => {
                let parent = Rc::clone(environment);
                let members = self.group_members(code);
                let group = Group { code, members, computed: Rc::default() };
                let scope = GroupScope { group, parent, computed: Rc::default() };
                let environment = Rc::new(EnvironmentNode::Group(scope));
                for binding in bindings.iter() {
                    self.member(at(binding.expression), &environment, fuel)?;
                }
                self.evaluate(at(*body), &environment, fuel)
            }
            ExpressionKind::TrivialEvidence => {
                Some(Value::from_static(Static::Record { fields: Vec::new(), origin: None }))
            }
            ExpressionKind::SynthesizedEvidence { evidence } => {
                Some(self.synthesized_evidence(evidence))
            }
            _ => None,
        }
    }

    pub(crate) fn member_fuel(&self, code: Code) -> u32 {
        EVALUATION_FUEL * self.member_leaves(code).len().max(1) as u32
    }

    fn member_leaves(&self, code: Code) -> Vec<ExpressionId> {
        let module = self.module(code.module);
        let mut leaves = Vec::new();
        let mut pending = vec![code.expression];
        while let Some(expression) = pending.pop() {
            match &module.storage[expression].kind {
                ExpressionKind::Record { fields } => {
                    pending.extend(fields.iter().rev().map(|field| field.expression));
                }
                _ => leaves.push(expression),
            }
        }
        leaves
    }

    fn record_read(&mut self, code: Code) {
        if let Some(reads) = &mut self.group_reads {
            reads.push(code);
        }
    }

    pub(crate) fn member_reads(&mut self, code: Code, group: &Environment) -> Option<Vec<Code>> {
        let mut fuel = self.member_fuel(code);
        self.group_reads = Some(Vec::new());
        let value = self.member(code, group, &mut fuel);
        let reads = self.group_reads.take();
        value.and(reads)
    }

    pub(crate) fn computed_leaves(
        &mut self,
        code: Code,
        environment: &Environment,
        members: &[LocalId],
    ) -> Vec<ExpressionId> {
        let mut leaves = self.member_leaves(code);
        leaves.retain(|&expression| {
            let leaf = Code { module: code.module, expression };
            let free = self.free_locals(leaf);
            if free.iter().any(|local| members.contains(local)) {
                return false;
            }

            let mut fuel = EVALUATION_FUEL;
            self.evaluate(leaf, environment, &mut fuel).is_none()
        });
        leaves
    }

    pub(crate) fn member(
        &mut self,
        code: Code,
        environment: &Environment,
        fuel: &mut u32,
    ) -> Option<Value> {
        if let EnvironmentNode::Group(scope) = &**environment
            && let Some(value) = scope.computed_value(code.expression)
        {
            self.record_read(code);
            return Some(value);
        }

        let kind = &self.module(code.module).storage[code.expression].kind;
        if let ExpressionKind::Abstraction { .. } | ExpressionKind::UncurriedAbstraction { .. } =
            kind
        {
            let environment = Rc::clone(environment);
            let bound = Vec::new();
            let function = Static::Function { code, bound, environment, inline: false };
            return Some(Value::from_static(function));
        }

        if let ExpressionKind::Record { fields } = kind {
            let mut values = Vec::with_capacity(fields.len());
            for field in fields.iter() {
                let field_code = Code { module: code.module, expression: field.expression };
                let value = self.member(field_code, environment, fuel)?;
                values.push((self.label(&field.field.name), value));
            }
            let group = Rc::clone(environment);
            let origin = Some(Origin { group, expression: code.expression });
            return Some(Value::from_static(Static::Record { fields: values, origin }));
        }

        if self.selects_effect(code, environment) {
            let environment = Rc::clone(environment);
            return Some(Value::from_static(Static::Thunk { code, environment, inline: false }));
        }

        let value = self.evaluate(code, environment, fuel)?;
        Some(self.without_inlining(value))
    }

    fn selects_effect(&self, code: Code, environment: &Environment) -> bool {
        let module = self.module(code.module);
        let mut has_effect = false;
        let mut pending = vec![code.expression];
        while let Some(expression) = pending.pop() {
            match &module.storage[expression].kind {
                ExpressionKind::Effect { .. } => has_effect = true,
                ExpressionKind::Local { .. } if is_repeatable(module, expression, environment) => {}
                ExpressionKind::IfThenElse { condition, then, else_ } => {
                    if !is_repeatable(module, *condition, environment) {
                        return false;
                    }
                    pending.extend([*then, *else_]);
                }
                ExpressionKind::Case { scrutinees, alternatives } => {
                    let mut scrutinees = scrutinees.iter();
                    if !scrutinees.all(|&value| is_repeatable(module, value, environment)) {
                        return false;
                    }
                    pending.extend(alternatives.iter().map(|alternative| alternative.expression));
                }
                ExpressionKind::Guarded { alternatives } => {
                    for alternative in alternatives.iter() {
                        let mut guards = alternative.guards.iter();
                        let repeatable = guards.all(|guard| match guard {
                            Guard::Boolean(condition) => {
                                is_repeatable(module, *condition, environment)
                            }
                            Guard::Pattern { expression, .. } => {
                                is_repeatable(module, *expression, environment)
                            }
                        });
                        if !repeatable {
                            return false;
                        }
                        pending.push(alternative.expression);
                    }
                }
                _ => {
                    return false;
                }
            }
        }
        has_effect
    }

    fn call_static(&mut self, function: &Value, fuel: &mut u32) -> Option<Value> {
        let Value::Static(inner) = function else {
            return None;
        };
        let Static::Function { code, bound, environment, inline } = &**inner else {
            return None;
        };
        let (parameters, _) = self.abstraction(*code);
        if parameters.len() != bound.len() {
            return None;
        }

        self.evaluate_body(*code, bound, environment, *inline, fuel)
    }

    pub(crate) fn apply_static(
        &mut self,
        function: &Value,
        mut arguments: Vec<Value>,
        fuel: &mut u32,
    ) -> Option<Value> {
        if arguments.is_empty() {
            return Some(function.clone());
        }
        let Value::Static(inner) = function else {
            return None;
        };
        match &**inner {
            Static::Function { code, bound, environment, inline } => {
                let (parameters, _) = self.abstraction(*code);
                let needed = parameters.len() - bound.len();
                if arguments.len() < needed {
                    let mut bound = bound.clone();
                    bound.extend(arguments);
                    return Some(Value::from_static(Static::Function {
                        code: *code,
                        bound,
                        environment: Rc::clone(environment),
                        inline: *inline,
                    }));
                }
                let rest = arguments.split_off(needed);
                let mut all = bound.clone();
                all.extend(arguments);
                let result = self.evaluate_body(*code, &all, environment, *inline, fuel)?;
                self.apply_static(&result, rest, fuel)
            }
            Static::Foreign { global, bound } => {
                let signature = self.foreign_signature(*global);
                let parameters = signature.parameters.len();
                let effect = signature.effect;
                let mut all = bound.clone();
                all.extend(arguments);
                if all.len() < parameters {
                    return Some(Value::from_static(Static::Foreign {
                        global: *global,
                        bound: all,
                    }));
                }
                if all.len() == parameters && effect {
                    return Some(Value::from_static(Static::ForeignEffect {
                        global: *global,
                        arguments: all,
                    }));
                }
                None
            }
            Static::Constructor { global, bound } => {
                let GlobalKind::Constructor { arity, .. } = self.global(*global).kind else {
                    return None;
                };
                let mut all = bound.clone();
                all.extend(arguments);
                if all.len() < arity {
                    return Some(Value::from_static(Static::Constructor {
                        global: *global,
                        bound: all,
                    }));
                }
                None
            }
            Static::Intrinsic { intrinsic, bound } => {
                let mut all = bound.clone();
                all.extend(arguments);
                let arity = intrinsic.arity();
                if all.len() < arity {
                    return Some(Value::from_static(Static::Intrinsic {
                        intrinsic: *intrinsic,
                        bound: all,
                    }));
                }
                let rest = all.split_off(arity);
                let result = saturate_intrinsic(*intrinsic, all)?;
                self.apply_static(&result, rest, fuel)
            }
            _ => None,
        }
    }

    pub(crate) fn evaluate_body(
        &mut self,
        code: Code,
        arguments: &[Value],
        environment: &Environment,
        inline: bool,
        fuel: &mut u32,
    ) -> Option<Value> {
        let (parameters, body) = self.abstraction(code);
        let parameters = parameters.to_vec();
        let module = self.module(code.module);
        let mut environment = Rc::clone(environment);
        for (&pattern, argument) in parameters.iter().zip(arguments) {
            match &module.storage[pattern].kind {
                PatternKind::Variable(parameter) => {
                    environment = bind(&environment, parameter.id, argument.clone());
                }
                PatternKind::Wildcard => {}
                _ => {
                    return None;
                }
            }
        }
        let body = Code { module: code.module, expression: body };
        let result = self.evaluate(body, &environment, fuel)?;
        if inline { Some(result) } else { Some(self.without_inlining(result)) }
    }

    fn is_closed(&mut self, value: &Value, visited: &mut Vec<GroupScope>) -> bool {
        let Value::Static(inner) = value else {
            return false;
        };
        match &**inner {
            Static::Integer(_)
            | Static::Number(_)
            | Static::Boolean(_)
            | Static::Char(_)
            | Static::String(_)
            | Static::Unit
            | Static::Caf(_) => true,
            Static::Function { bound, environment, code, .. } => {
                bound.iter().all(|value| self.is_closed(value, visited))
                    && self.environment_is_closed(*code, environment, visited)
            }
            Static::Thunk { code, environment, .. } | Static::Suspension { code, environment } => {
                self.environment_is_closed(*code, environment, visited)
            }
            Static::Cell(_) => false,
            Static::Foreign { bound, .. }
            | Static::Constructor { bound, .. }
            | Static::Product { fields: bound, .. }
            | Static::Intrinsic { bound, .. }
            | Static::ForeignEffect { arguments: bound, .. } => {
                bound.iter().all(|value| self.is_closed(value, visited))
            }
            Static::Record { fields, .. } => {
                fields.iter().all(|(_, value)| self.is_closed(value, visited))
            }
            Static::PureEffect { value } => self.is_closed(value, visited),
            Static::BindEffect { action, continuation } => {
                self.is_closed(action, visited) && self.is_closed(continuation, visited)
            }
            Static::MapEffect { function, action } => {
                self.is_closed(function, visited) && self.is_closed(action, visited)
            }
        }
    }

    fn environment_is_closed(
        &mut self,
        code: Code,
        environment: &Environment,
        visited: &mut Vec<GroupScope>,
    ) -> bool {
        let free = self.free_locals(code);
        self.locals_are_closed(&free, environment, visited)
    }

    fn locals_are_closed(
        &mut self,
        locals: &[LocalId],
        environment: &Environment,
        visited: &mut Vec<GroupScope>,
    ) -> bool {
        locals.iter().all(|&local| {
            if let Some((_, scope)) = lookup_group(environment, local) {
                if !scope.computed.is_empty() {
                    return false;
                }
                if visited.iter().any(|visited| visited.is_same(scope)) {
                    return true;
                }

                visited.push(scope.clone());
                let locals = self.group_locals(&scope.group);
                return self.locals_are_closed(&locals, &scope.parent, visited);
            }
            match lookup(environment, local) {
                Some(Binding::Value(value)) => self.is_closed(&value, visited),
                _ => false,
            }
        })
    }
}

pub(crate) fn saturate_intrinsic(intrinsic: Intrinsic, mut arguments: Vec<Value>) -> Option<Value> {
    let value = match intrinsic {
        Intrinsic::Identity => arguments.pop().unwrap_or_else(|| {
            unreachable!("invariant violated: an identity application has no argument")
        }),
        Intrinsic::PureEffect => {
            let value = arguments
                .pop()
                .unwrap_or_else(|| unreachable!("invariant violated: a pure effect has no value"));
            Value::from_static(Static::PureEffect { value })
        }
        Intrinsic::BindEffect => {
            let continuation = arguments.pop();
            let action = arguments.pop();
            let (Some(action), Some(continuation)) = (action, continuation) else {
                unreachable!("invariant violated: an effect bind has missing operands");
            };
            Value::from_static(Static::BindEffect { action, continuation })
        }
        Intrinsic::Const => {
            arguments.truncate(1);
            arguments.pop().unwrap_or_else(|| {
                unreachable!("invariant violated: a constant function has no value")
            })
        }
        Intrinsic::MapEffect => {
            let action = arguments.pop();
            let function = arguments.pop();
            let (Some(function), Some(action)) = (function, action) else {
                unreachable!("invariant violated: an effect map has missing operands");
            };
            Value::from_static(Static::MapEffect { function, action })
        }
        Intrinsic::RunEffect | Intrinsic::Primitive { .. } | Intrinsic::Ordering(_) => {
            return None;
        }
    };
    Some(value)
}

pub(crate) fn project(record: &Value, label: crate::ir::LabelId) -> Option<Value> {
    let Value::Static(inner) = record else {
        return None;
    };
    let Static::Record { fields, .. } = &**inner else {
        return None;
    };
    fields.iter().find(|&&(field, _)| field == label).map(|(_, value)| value.clone())
}

pub(crate) fn literal_value(literal: &Literal) -> Option<Value> {
    let value = match literal {
        Literal::String(string) => Static::String(string.as_utf16().into()),
        Literal::Char(character) => Static::Char(*character as u32),
        Literal::Boolean(boolean) => Static::Boolean(*boolean),
        Literal::Integer(integer) => Static::Integer(*integer as i32),
        Literal::Number(number) => Static::Number(number.parse::<f64>().ok()?.to_bits()),
    };
    Some(Value::from_static(value))
}

fn is_repeatable(module: &Module, expression: ExpressionId, environment: &Environment) -> bool {
    match &module.storage[expression].kind {
        ExpressionKind::Literal { .. } => true,
        ExpressionKind::Local { parameter } => match lookup(environment, parameter.id) {
            Some(Binding::Value(Value::Static(inner))) => !matches!(*inner, Static::Cell(_)),
            Some(Binding::Member { .. }) => false,
            Some(Binding::Value(Value::Dynamic(..))) | None => true,
        },
        ExpressionKind::Project { record, .. } => is_repeatable(module, *record, environment),
        ExpressionKind::Unary { value, .. } => is_repeatable(module, *value, environment),
        ExpressionKind::Binary { operator: BinaryOperator::StringAppend, .. } => false,
        ExpressionKind::Binary { left, right, .. } => {
            is_repeatable(module, *left, environment) && is_repeatable(module, *right, environment)
        }
        _ => false,
    }
}
