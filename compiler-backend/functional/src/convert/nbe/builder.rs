use std::rc::Rc;

use crate::tree::{Field, Literal, Representation};

use super::{Evaluator, KnownTerm, LocalBinding, SharedValue, Value};

type Fields = Vec<(Field, SharedValue)>;

fn set_field(fields: &mut Fields, field: Field, value: SharedValue) {
    if let Some((_, current)) = fields.iter_mut().find(|(other, _)| other.name == field.name) {
        *current = value;
    } else {
        fields.push((field, value));
    }
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    pub fn build_record(
        &self,
        builder: &SharedValue,
        source: Option<(&SharedValue, &SharedValue)>,
    ) -> Option<SharedValue> {
        let mut lets = Vec::new();
        let origin = self.call_origin.get();
        let builder =
            self.strict(Rc::clone(builder), "builder", Representation::Heap, origin, &mut lets)?;

        let start = match source {
            None => Rc::new(Value::Update(None, Vec::new())),
            Some((record, _))
                if matches!(record.as_ref(), Value::Record(_) | Value::Update(None, _)) =>
            {
                Rc::new(Value::Update(None, self.record_fields(record, &mut lets)?))
            }
            Some((_, copy)) => {
                self.capture(Rc::clone(copy), "record", Representation::Heap, origin, &mut lets)?
            }
        };

        let start = Rc::new(Value::Building(start));
        let result = self.apply(builder, vec![start], false, false)?;
        let result = self.strict(result, "result", Representation::Heap, origin, &mut lets)?;
        let Value::Building(record) = result.as_ref() else { return None };

        self.built_record.set(true);
        Some(self.wrap(lets, Rc::clone(record)))
    }

    fn record_fields(&self, record: &SharedValue, lets: &mut Vec<LocalBinding>) -> Option<Fields> {
        let (Value::Record(fields) | Value::Update(None, fields)) = record.as_ref() else {
            return None;
        };

        let fields = fields.iter().map(|(field, value)| {
            if field.name == "__proto__" {
                return None;
            }

            let value = self.strict(
                Rc::clone(value),
                &field.name,
                Representation::Uniform,
                self.call_origin.get(),
                lets,
            )?;

            Some((Field::clone(field), value))
        });
        fields.collect()
    }

    pub fn builder_step(&self, known: KnownTerm, arguments: &[SharedValue]) -> Option<SharedValue> {
        let (record, operands) = arguments.split_last()?;
        let Value::Building(record) = record.as_ref() else { return None };

        let label = |value: &SharedValue| {
            let Value::Literal(Literal::String(text), _) = value.as_ref() else { return None };
            let name = text.to_utf8().ok()?;
            (name != "__proto__").then(|| self.context.label_field(name.into()))
        };

        let (key, rest) = operands.split_first()?;
        let field = label(key)?;
        let origin = self.call_origin.get();
        let mut lets = Vec::new();

        let value = match (known, rest) {
            (KnownTerm::RecordBuilderUnsafeInsert, [value]) => Rc::clone(value),
            (KnownTerm::RecordBuilderUnsafeModify, [function]) => {
                let current = match record.as_ref() {
                    Value::Update(None, fields) => {
                        let (_, value) =
                            fields.iter().find(|(other, _)| other.name == field.name)?;
                        Rc::clone(value)
                    }
                    Value::Local(..) => self.project(Rc::clone(record), &field)?,
                    _ => return None,
                };

                let function = self.strict(
                    Rc::clone(function),
                    "modify",
                    Representation::Heap,
                    origin,
                    &mut lets,
                )?;
                self.detach_callback(&function);
                self.apply(function, vec![current], false, false)?
            }
            (KnownTerm::RecordBuilderUnsafeDelete, [])
            | (KnownTerm::RecordBuilderUnsafeRename, [_]) => {
                let Value::Update(None, fields) = record.as_ref() else { return None };
                let mut fields = fields.clone();
                let position = fields.iter().position(|(other, _)| other.name == field.name)?;
                let (_, value) = fields.remove(position);

                if let [to] = rest {
                    let to = label(to)?;
                    if field.name == to.name
                        || fields.iter().any(|(other, _)| other.name == to.name)
                    {
                        return None;
                    }

                    fields.push((to, value));
                }

                return Some(Rc::new(Value::Building(Rc::new(Value::Update(None, fields)))));
            }
            _ => return None,
        };

        let result = match record.as_ref() {
            Value::Update(None, fields) => {
                let value =
                    self.strict(value, &field.name, Representation::Uniform, origin, &mut lets)?;
                let mut fields = fields.clone();
                set_field(&mut fields, field, value);
                Rc::new(Value::Update(None, fields))
            }
            Value::Local(..) => {
                let write = Rc::new(Value::Write(Rc::clone(record), field, value));
                self.capture(write, "record", Representation::Heap, origin, &mut lets)?
            }
            _ => return None,
        };

        Some(self.wrap(lets, Rc::new(Value::Building(result))))
    }

    pub fn union_records(&self, left: &SharedValue, right: &SharedValue) -> Option<SharedValue> {
        let mut lets = Vec::new();
        let mut left = Rc::clone(left);
        while let Value::Let(binding, body) = left.as_ref() {
            lets.push(binding.clone());
            left = Rc::clone(body);
        }

        let overrides = self.record_fields(&left, &mut lets)?;
        let (base, mut fields) = match right.as_ref() {
            Value::Building(record) => (None, self.record_fields(record, &mut lets)?),
            Value::Global(global) => {
                let record = self.unfold(global, 0)?;
                let Value::Record(fields) = record.as_ref() else { return None };
                if fields.iter().any(|(field, _)| field.name == "__proto__") {
                    return None;
                }

                (Some(Rc::clone(right)), Vec::new())
            }
            _ => (None, self.record_fields(right, &mut lets)?),
        };

        for (field, value) in overrides {
            set_field(&mut fields, field, value);
        }

        let record = Rc::new(Value::Update(base, fields));
        let result = match right.as_ref() {
            Value::Building(..) => Rc::new(Value::Building(record)),
            _ => record,
        };

        Some(self.wrap(lets, result))
    }
}
