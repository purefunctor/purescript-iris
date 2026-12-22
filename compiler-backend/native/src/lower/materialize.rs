use std::rc::Rc;

use crate::ir::{Constant, ConstantId, Type, Value as InstructionValue, Variable, Word};

use super::value::{Captures, Key, Static, Value};
use super::{FunctionLowering, GlobalKind, KeyPolicy, Lowerer};

impl<'m> Lowerer<'m> {
    fn constant<C>(&mut self, key: (Key, Option<u32>), constant: C) -> ConstantId
    where
        C: FnOnce(&mut Lowerer<'m>) -> Constant,
    {
        if let Some(&id) = self.constants.get(&key) {
            return id;
        }
        let constant = constant(self);
        let id = ConstantId(self.program.constants.len() as u32);
        self.program.constants.push(constant);
        self.constants.insert(key, id);
        id
    }

    pub(crate) fn remaining_arity(&self, value: &Static) -> Option<u32> {
        let arity = match value {
            Static::Function { code, bound, .. } => {
                let (parameters, _) = self.abstraction(*code);
                parameters.len() - bound.len()
            }
            Static::Foreign { global, bound } => {
                self.foreign_signature(*global).parameters.len() - bound.len()
            }
            Static::Constructor { global, bound } => {
                let GlobalKind::Constructor { arity, .. } = self.global(*global).kind else {
                    return None;
                };
                arity - bound.len()
            }
            Static::Intrinsic { intrinsic, bound } => intrinsic.arity() - bound.len(),
            Static::Thunk { .. }
            | Static::Suspension { .. }
            | Static::ForeignEffect { .. }
            | Static::PureEffect { .. }
            | Static::BindEffect { .. }
            | Static::MapEffect { .. } => 0,
            _ => {
                return None;
            }
        };
        Some(arity as u32)
    }

    fn string_constant(&mut self, string: &Rc<[u16]>) -> ConstantId {
        let units = string.to_vec();
        self.constant((Key::String(Rc::clone(string)), None), |_| Constant::String(units))
    }
}

impl FunctionLowering<'_, '_> {
    pub(crate) fn materialize(&mut self, value: &Value, target: Type) -> Variable {
        let variable = match value {
            Value::Dynamic(variable, _) => *variable,
            Value::Static(inner) => self.materialize_static(value, inner),
        };
        self.builder.convert(variable, target)
    }

    fn materialize_static(&mut self, value: &Value, inner: &Static) -> Variable {
        match inner {
            Static::Integer(integer) => {
                self.builder.emit(InstructionValue::Integer(*integer), Type::Int)
            }
            Static::Number(number) => {
                self.builder.emit(InstructionValue::Number(*number), Type::Number)
            }
            Static::Boolean(boolean) => {
                self.builder.emit(InstructionValue::Boolean(*boolean), Type::Boolean)
            }
            Static::Char(character) => {
                self.builder.emit(InstructionValue::Char(*character), Type::Char)
            }
            Static::Unit => self.builder.emit(InstructionValue::Unit, Type::Uniform),
            Static::Caf(global) => {
                let caf = self.lowerer.caf(*global);
                self.builder.emit(InstructionValue::Caf(caf), Type::Uniform)
            }
            _ => {
                if let Some(Word::Constant(constant)) = self.constant_word(value) {
                    return self.builder.emit(InstructionValue::Constant(constant), Type::Heap);
                }
                if let Static::Record { fields } = inner {
                    let labels = fields.iter().map(|&(label, _)| label).collect();
                    let shape = self.lowerer.shape(labels);
                    let fields = fields.iter().map(|(_, field)| field);
                    let fields = fields.map(|field| self.materialize(field, Type::Uniform));
                    let fields = fields.collect();
                    return self
                        .builder
                        .emit(InstructionValue::Record { shape, fields }, Type::Heap);
                }
                let identity = Rc::as_ptr(inner_rc(value));
                if let Some(&(_, block, variable)) = self.materialized.get(&identity)
                    && block == self.builder.current
                {
                    return variable;
                }
                let arity = self.lowerer.remaining_arity(inner).unwrap_or_else(|| {
                    unreachable!("invariant violated: materializing a value with no runtime form")
                });
                let mut captured = Captures::default();
                let key = self.top_key(value, KeyPolicy::Worker { depth: 1 }, &mut captured);
                let function = self.lowerer.adapter(key, arity);
                let captures = captured.variables.into_iter();
                let captures = captures.map(|dynamic| self.builder.convert(dynamic, Type::Uniform));
                let captures = captures.collect();
                let closure = InstructionValue::Closure { function, arity, captures };
                let variable = self.builder.emit(closure, Type::Heap);
                let entry = (Rc::clone(inner_rc(value)), self.builder.current, variable);
                self.materialized.insert(identity, entry);
                variable
            }
        }
    }

    pub(crate) fn constant_word(&mut self, value: &Value) -> Option<Word> {
        let Value::Static(inner) = value else {
            return None;
        };
        let word = match &**inner {
            Static::Integer(integer) => Word::Integer(*integer),
            Static::Number(number) => Word::Number(*number),
            Static::Boolean(boolean) => Word::Boolean(*boolean),
            Static::Char(character) => Word::Char(*character),
            Static::Unit => Word::Unit,
            Static::Caf(_) => {
                return None;
            }
            Static::String(string) => Word::Constant(self.lowerer.string_constant(string)),
            Static::Record { fields } => {
                let mut words = Vec::with_capacity(fields.len());
                for (_, field) in fields {
                    words.push(self.constant_word(field)?);
                }
                let key = self.key(value, KeyPolicy::Closed, &mut Captures::default())?;
                let labels = fields.iter().map(|&(label, _)| label).collect();
                let shape = self.lowerer.shape(labels);
                Word::Constant(
                    self.lowerer
                        .constant((key, None), |_| Constant::Record { shape, fields: words }),
                )
            }
            Static::Constructor { global, bound } if bound.is_empty() => {
                let GlobalKind::Constructor { arity, tag } = self.lowerer.global(*global).kind
                else {
                    return None;
                };
                if arity == 0 {
                    let key = Key::Constructor { global: *global, bound: Vec::new() };
                    let data = Constant::Data { tag, fields: Vec::new() };
                    Word::Constant(self.lowerer.constant((key, None), |_| data))
                } else {
                    self.constant_closure(value)?
                }
            }
            _ => self.constant_closure(value)?,
        };
        Some(word)
    }

    fn constant_closure(&mut self, value: &Value) -> Option<Word> {
        let Value::Static(inner) = value else {
            return None;
        };
        let arity = self.lowerer.remaining_arity(inner)?;
        let key = self.key(value, KeyPolicy::Closed, &mut Captures::default())?;
        if !key.is_closed() {
            return None;
        }
        let function = self.lowerer.adapter(key.clone(), arity);
        let constant = Constant::Closure { function, arity };
        Some(Word::Constant(self.lowerer.constant((key, Some(arity)), |_| constant)))
    }
}

fn inner_rc(value: &Value) -> &Rc<Static> {
    let Value::Static(inner) = value else {
        unreachable!("invariant violated: a dynamic value reached static materialization");
    };
    inner
}
