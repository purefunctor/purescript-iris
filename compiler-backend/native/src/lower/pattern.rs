use std::rc::Rc;

use functional::tree::{
    CaseAlternative, ExpressionId, ExpressionKind, Guard, GuardedAlternative, Literal, PatternId,
    PatternKind,
};

use crate::error::{NativeResult, unsupported};
use crate::ir::{
    BlockId, Comparison, Operand, Primitive, Terminator, Type, Value as InstructionValue,
};
use crate::lower::evaluate::{literal_value, project};
use crate::lower::expression::{Destination, Join};
use crate::lower::value::{Code, Environment, Static, Value, bind};
use crate::lower::{FunctionLowering, GlobalKind, Mode};

impl FunctionLowering<'_, '_> {
    pub(crate) fn case(
        &mut self,
        module: u32,
        scrutinees: &[ExpressionId],
        alternatives: &[CaseAlternative],
        environment: &Environment,
        mode: Mode,
        destination: Destination,
    ) -> NativeResult<Option<Value>> {
        let mut values = Vec::with_capacity(scrutinees.len());
        for &scrutinee in scrutinees {
            values.push(self.value(Code { module, expression: scrutinee }, environment)?);
        }
        let mut join = Join::default();
        for alternative in alternatives {
            let next = self.builder.empty_block();
            let mut alternative_environment = Rc::clone(environment);
            for (&pattern, value) in alternative.patterns.iter().zip(&values) {
                alternative_environment = self.match_pattern(
                    module,
                    pattern,
                    value.clone(),
                    &alternative_environment,
                    next,
                )?;
            }
            let code = Code { module, expression: alternative.expression };
            let kind = &self.lowerer.module(module).storage[alternative.expression].kind;
            if let ExpressionKind::Guarded { alternatives: guarded } = kind {
                self.guarded(
                    module,
                    guarded,
                    &alternative_environment,
                    mode,
                    destination,
                    next,
                    &mut join,
                )?;
            } else {
                let result = self.expression(code, &alternative_environment, mode, destination)?;
                self.arm(&mut join, result);
            }
            self.builder.switch_to(next);
        }
        self.fail("pattern match failure");
        Ok(self.close(join, destination))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn guarded(
        &mut self,
        module: u32,
        alternatives: &[GuardedAlternative],
        environment: &Environment,
        mode: Mode,
        destination: Destination,
        failure: BlockId,
        join: &mut Join,
    ) -> NativeResult<()> {
        for alternative in alternatives {
            let next = self.builder.empty_block();
            let mut scope = Rc::clone(environment);
            for guard in alternative.guards.iter() {
                match guard {
                    Guard::Boolean(condition) => {
                        let code = Code { module, expression: *condition };
                        let condition = self.value(code, &scope)?;
                        let condition = self.materialize(&condition, Type::Boolean);
                        self.test(condition, next);
                    }
                    Guard::Pattern { expression, pattern } => {
                        let code = Code { module, expression: *expression };
                        let value = self.value(code, &scope)?;
                        scope = self.match_pattern(module, *pattern, value, &scope, next)?;
                    }
                }
            }
            let expression = Code { module, expression: alternative.expression };
            let result = self.expression(expression, &scope, mode, destination)?;
            self.arm(join, result);
            self.builder.switch_to(next);
        }
        self.builder.terminate(Terminator::Jump { target: failure, arguments: Vec::new() });
        Ok(())
    }

    pub(crate) fn match_pattern(
        &mut self,
        module: u32,
        pattern: PatternId,
        value: Value,
        environment: &Environment,
        failure: BlockId,
    ) -> NativeResult<Environment> {
        let storage = &self.lowerer.module(module).storage;
        match &storage[pattern].kind {
            PatternKind::Variable(parameter) => {
                let value = self.bind_value(value, parameter.representation);
                Ok(bind(environment, parameter.id, value))
            }
            PatternKind::Named { parameter, pattern } => {
                let pattern = *pattern;
                let bound = self.bind_value(value.clone(), parameter.representation);
                let environment = bind(environment, parameter.id, bound);
                self.match_pattern(module, pattern, value, &environment, failure)
            }
            PatternKind::Wildcard => Ok(Rc::clone(environment)),
            PatternKind::Literal(literal) => {
                self.match_literal(literal, &value, failure)?;
                Ok(Rc::clone(environment))
            }
            PatternKind::Constructor { global, arguments } => {
                let arguments = std::sync::Arc::clone(arguments);
                let index = self.lowerer.global_index(&global.id).ok();
                if let Value::Static(inner) = &value
                    && let Static::Product { global, fields } = &**inner
                    && Some(*global) == index
                {
                    let mut scope = Rc::clone(environment);
                    for (&argument, field) in arguments.iter().zip(fields) {
                        scope =
                            self.match_pattern(module, argument, field.clone(), &scope, failure)?;
                    }
                    return Ok(scope);
                }
                let constructor = index.and_then(|index| match self.lowerer.global(index).kind {
                    GlobalKind::Constructor { arity, tag } => Some((arity, tag)),
                    _ => None,
                });
                let Some((arity, tag)) = constructor else {
                    let [argument] = arguments.as_ref() else {
                        return unsupported("a pattern on an unknown constructor");
                    };
                    return self.match_pattern(module, *argument, value, environment, failure);
                };
                let object = self.materialize(&value, Type::Heap);
                let found = self.builder.emit(InstructionValue::Tag { object }, Type::Int);
                let expected = self.builder.emit(InstructionValue::Integer(tag as i32), Type::Int);
                let operand = Operand::Integer;
                let equal = Primitive::Compare { operand, comparison: Comparison::Equal };
                let condition = InstructionValue::Primitive {
                    operator: equal,
                    arguments: vec![found, expected],
                };
                let condition = self.builder.emit(condition, Type::Boolean);
                self.test(condition, failure);
                let mut scope = Rc::clone(environment);
                for (index, &argument) in arguments.iter().enumerate() {
                    if matches!(storage[argument].kind, PatternKind::Wildcard) {
                        continue;
                    }
                    let field = InstructionValue::Field {
                        object,
                        index: index as u32,
                        fields: arity as u32,
                    };
                    let field = self.builder.emit(field, Type::Uniform);
                    let field = Value::Dynamic(field, Type::Uniform);
                    scope = self.match_pattern(module, argument, field, &scope, failure)?;
                }
                Ok(scope)
            }
            PatternKind::Array(patterns) => {
                let patterns = std::sync::Arc::clone(patterns);
                let array = self.materialize(&value, Type::Heap);
                let length = InstructionValue::Primitive {
                    operator: Primitive::ArrayLength,
                    arguments: vec![array],
                };
                let length = self.builder.emit(length, Type::Int);
                let expected = InstructionValue::Integer(patterns.len() as i32);
                let expected = self.builder.emit(expected, Type::Int);
                let operand = Operand::Integer;
                let equal = Primitive::Compare { operand, comparison: Comparison::Equal };
                let condition = InstructionValue::Primitive {
                    operator: equal,
                    arguments: vec![length, expected],
                };
                let condition = self.builder.emit(condition, Type::Boolean);
                self.test(condition, failure);
                let mut scope = Rc::clone(environment);
                for (position, &element) in patterns.iter().enumerate() {
                    let index = InstructionValue::Integer(position as i32);
                    let index = self.builder.emit(index, Type::Int);
                    let item = InstructionValue::ArrayIndex { array, index };
                    let item = self.builder.emit(item, Type::Uniform);
                    let item = Value::Dynamic(item, Type::Uniform);
                    scope = self.match_pattern(module, element, item, &scope, failure)?;
                }
                Ok(scope)
            }
            PatternKind::Record(fields) => {
                let fields = fields.iter().map(|field| (field.field.name.clone(), field.pattern));
                let fields = fields.collect::<Vec<_>>();
                let mut scope = Rc::clone(environment);
                let mut record = None;
                for (name, pattern) in fields {
                    let label = self.lowerer.label(&name);
                    let field = match project(&value, label) {
                        Some(field) => field,
                        None => {
                            let materialize = || self.materialize(&value, Type::Heap);
                            let object = *record.get_or_insert_with(materialize);
                            let get = InstructionValue::RecordGet { record: object, label };
                            Value::Dynamic(self.builder.emit(get, Type::Uniform), Type::Uniform)
                        }
                    };
                    scope = self.match_pattern(module, pattern, field, &scope, failure)?;
                }
                Ok(scope)
            }
        }
    }

    fn match_literal(
        &mut self,
        literal: &Literal,
        value: &Value,
        failure: BlockId,
    ) -> NativeResult<()> {
        let (operand, operand_type) = match literal {
            Literal::Integer(_) => (Operand::Integer, Type::Int),
            Literal::Number(_) => (Operand::Number, Type::Number),
            Literal::Boolean(_) => (Operand::Boolean, Type::Boolean),
            Literal::Char(_) => (Operand::Char, Type::Char),
            Literal::String(_) => (Operand::String, Type::Heap),
        };
        let Some(expected) = literal_value(literal) else {
            return unsupported(format!("the literal pattern {literal:?}"));
        };
        let found = self.materialize(value, operand_type);
        let expected = self.materialize(&expected, operand_type);
        let equal = Primitive::Compare { operand, comparison: Comparison::Equal };
        let arguments = vec![found, expected];
        let condition = InstructionValue::Primitive { operator: equal, arguments };
        let condition = self.builder.emit(condition, Type::Boolean);
        self.test(condition, failure);
        let _ = Static::Unit;
        Ok(())
    }
}
