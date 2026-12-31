use std::rc::Rc;

use functional::tree::ExpressionId;

use crate::ir::{BlockId, Constant, ConstantId, Type, Value as InstructionValue, Variable, Word};
use crate::lower::value::{Captures, Environment, Key, Origin, Static, Value};
use crate::lower::{BuiltRecords, FunctionLowering, GlobalKind, KeyPolicy, Lowerer};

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
    pub(crate) fn construct(&mut self, tag: u32, fields: &[Value]) -> Variable {
        let fields = fields.iter().map(|field| self.materialize(field, Type::Uniform));
        let fields = fields.collect();
        let construct = InstructionValue::Construct { tag, fields, token: None };
        self.builder.emit(construct, Type::Heap)
    }

    pub(crate) fn materialize(&mut self, value: &Value, target: Type) -> Variable {
        let variable = match value {
            Value::Dynamic(variable, _) => *variable,
            Value::Static(inner) => self.materialize_static(value, inner),
        };
        self.builder.convert(variable, target)
    }

    fn materialize_static(&mut self, value: &Value, inner: &Rc<Static>) -> Variable {
        match &**inner {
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
            Static::Product { global, fields } => {
                let GlobalKind::Constructor { tag, .. } = self.lowerer.global(*global).kind else {
                    unreachable!("invariant violated: a product names a non-constructor");
                };
                self.construct(tag, fields)
            }
            Static::Caf(global) => {
                let caf = self.lowerer.caf(*global);
                self.builder.emit(InstructionValue::Caf(caf), Type::Uniform)
            }
            _ => {
                if let Static::Record { origin: Some(origin), .. } = &**inner
                    && let Some(variable) = self.built_record(origin)
                {
                    return variable;
                }
                if let Some(Word::Constant(constant)) = self.constant_word(value) {
                    return self.builder.emit(InstructionValue::Constant(constant), Type::Heap);
                }
                if let Static::Record { fields, origin } = &**inner {
                    let labels = fields.iter().map(|&(label, _)| label).collect();
                    let shape = self.lowerer.shape(labels);
                    let fields = fields.iter().map(|(_, field)| field);
                    let fields = fields.map(|field| self.materialize(field, Type::Uniform));
                    let fields = fields.collect();
                    let record = InstructionValue::Record { shape, fields };
                    let variable = self.builder.emit(record, Type::Heap);
                    if let Some(origin) = origin {
                        self.remember_record(origin, variable);
                    }
                    return variable;
                }
                let identity = Rc::as_ptr(inner);
                if let Some(&(_, block, variable)) = self.materialized.get(&identity)
                    && block == self.builder.current
                {
                    return variable;
                }
                let arity = self.lowerer.remaining_arity(inner).unwrap_or_else(|| {
                    unreachable!("invariant violated: materializing a value with no runtime form")
                });
                let mut captured = Captures::default();
                let policy = KeyPolicy::Worker { depth: 1, records: false };
                let key = self.top_key(value, policy, &mut captured);
                let function = self.lowerer.adapter(key, arity);
                let captures = captured.variables.into_iter();
                let captures = captures.map(|dynamic| self.builder.convert(dynamic, Type::Uniform));
                let captures = captures.collect();
                let closure = InstructionValue::Closure { function, arity, captures };
                let variable = self.builder.emit(closure, Type::Heap);
                let entry = (Rc::clone(inner), self.builder.current, variable);
                self.materialized.insert(identity, entry);
                variable
            }
        }
    }

    fn built_record(&self, origin: &Origin) -> Option<Variable> {
        let Origin { group, expression } = origin;
        let built = self.built_records.get(&Rc::as_ptr(group))?;
        let mut records = built.records.iter();
        let (_, block, variable) = records.find(|(built, _, _)| built == expression)?;
        self.dominates(*block).then_some(*variable)
    }

    pub(crate) fn built_records(&self, group: &Environment) -> Vec<(ExpressionId, Variable)> {
        let Some(built) = self.built_records.get(&Rc::as_ptr(group)) else {
            return Vec::new();
        };
        let records = built.records.iter().filter(|(_, block, _)| self.dominates(*block));
        let records = records.map(|&(expression, _, variable)| (expression, variable));
        let mut records = records.collect::<Vec<_>>();
        records.sort();
        records
    }

    pub(crate) fn remember_record(&mut self, origin: &Origin, variable: Variable) {
        let Origin { group, expression } = origin;
        let block = self.builder.current;
        let built = self.built_records.entry(Rc::as_ptr(group)).or_insert_with(|| {
            let records = Vec::new();
            BuiltRecords { _group: Rc::clone(group), records }
        });
        built.records.retain(|(built, _, _)| built != expression);
        built.records.push((*expression, block, variable));
    }

    fn dominates(&self, block: BlockId) -> bool {
        block == self.builder.current || block == BlockId(0)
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
            Static::Record { fields, .. } => {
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
        let function = self.lowerer.adapter(key.clone(), arity);
        let constant = Constant::Closure { function, arity };
        Some(Word::Constant(self.lowerer.constant((key, Some(arity)), |_| constant)))
    }
}
