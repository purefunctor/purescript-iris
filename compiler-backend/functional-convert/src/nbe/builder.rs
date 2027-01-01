use functional::tree::{Field, Literal, Representation};

use crate::nbe::{Evaluator, KnownTerm, LocalBinding, Value, ValueId};

type Fields = Vec<(Field, ValueId)>;

fn set_field(fields: &mut Fields, field: Field, value: ValueId) {
    if let Some((_, current)) = fields.iter_mut().find(|(other, _)| other.name == field.name) {
        *current = value;
    } else {
        fields.push((field, value));
    }
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn build_record(
        &mut self,
        builder: ValueId,
        source: Option<(ValueId, ValueId)>,
    ) -> Option<ValueId> {
        let mut lets = Vec::new();
        let origin = self.call_origin;
        let builder = self.strict(builder, "builder", Representation::Heap, origin, &mut lets)?;

        let start = match source {
            None => self.values.alloc(Value::Update { base: None, fields: Vec::new() }),
            Some((record, _))
                if matches!(
                    self.values[record],
                    Value::Record { .. } | Value::Update { base: None, .. }
                ) =>
            {
                let fields = self.record_fields(record, &mut lets)?;
                self.values.alloc(Value::Update { base: None, fields })
            }
            Some((_, copy)) => {
                self.capture(copy, "record", Representation::Heap, origin, &mut lets)?
            }
        };

        let start = self.values.alloc(Value::Building { record: start });
        let result = self.apply(builder, vec![start], false, false)?;
        let result = self.strict(result, "result", Representation::Heap, origin, &mut lets)?;
        let Value::Building { record } = &self.values[result] else { return None };

        self.progress.built_record = true;
        Some(self.wrap(lets, *record))
    }

    fn record_fields(&mut self, record: ValueId, lets: &mut Vec<LocalBinding>) -> Option<Fields> {
        let (Value::Record { fields } | Value::Update { base: None, fields }) =
            &self.values[record]
        else {
            return None;
        };

        let mut fields = fields.clone();
        for (field, value) in &mut fields {
            if field.name == "__proto__" {
                return None;
            }

            *value =
                self.strict(*value, &field.name, Representation::Uniform, self.call_origin, lets)?;
        }

        Some(fields)
    }

    pub fn builder_step(&mut self, known: KnownTerm, arguments: &[ValueId]) -> Option<ValueId> {
        let (record, operands) = arguments.split_last()?;
        let Value::Building { record } = self.values[*record] else { return None };

        let label = |value: &ValueId| {
            let Value::Literal { literal: Literal::String(text), .. } = &self.values[*value] else {
                return None;
            };
            let name = text.to_utf8().ok()?;
            (name != "__proto__").then(|| self.context.label_field(name.into()))
        };

        let (key, rest) = operands.split_first()?;
        let field = label(key)?;
        let origin = self.call_origin;
        let mut lets = Vec::new();

        let value = match (known, rest) {
            (KnownTerm::RecordBuilderUnsafeInsert, [value]) => *value,
            (KnownTerm::RecordBuilderUnsafeModify, [function]) => {
                let current = match &self.values[record] {
                    Value::Update { base: None, fields } => {
                        let (_, value) =
                            fields.iter().find(|(other, _)| other.name == field.name)?;
                        *value
                    }
                    Value::Local { .. } => self.project(record, &field)?,
                    _ => return None,
                };

                let function =
                    self.strict(*function, "modify", Representation::Heap, origin, &mut lets)?;
                self.detach_callback(function);
                self.apply(function, vec![current], false, false)?
            }
            (KnownTerm::RecordBuilderUnsafeDelete, [])
            | (KnownTerm::RecordBuilderUnsafeRename, [_]) => {
                let Value::Update { base: None, fields } = &self.values[record] else {
                    return None;
                };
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

                let record = self.values.alloc(Value::Update { base: None, fields });
                return Some(self.values.alloc(Value::Building { record }));
            }
            _ => return None,
        };

        let result = match &self.values[record] {
            Value::Update { base: None, fields } => {
                let mut fields = fields.clone();
                let value =
                    self.strict(value, &field.name, Representation::Uniform, origin, &mut lets)?;
                set_field(&mut fields, field, value);
                self.values.alloc(Value::Update { base: None, fields })
            }
            Value::Local { .. } => {
                let write = self.values.alloc(Value::Write { record, field, value });
                self.capture(write, "record", Representation::Heap, origin, &mut lets)?
            }
            _ => return None,
        };

        let result = self.values.alloc(Value::Building { record: result });
        Some(self.wrap(lets, result))
    }

    pub fn union_records(&mut self, mut left: ValueId, right: ValueId) -> Option<ValueId> {
        let mut lets = Vec::new();
        while let Value::Let { binding, body } = &self.values[left] {
            lets.push(binding.clone());
            left = *body;
        }

        let overrides = self.record_fields(left, &mut lets)?;
        let (base, mut fields) = match &self.values[right] {
            Value::Building { record } => (None, self.record_fields(*record, &mut lets)?),
            Value::Global { global } => {
                let record = self.unfold(&global.clone(), 0)?;
                let Value::Record { fields } = &self.values[record] else { return None };
                if fields.iter().any(|(field, _)| field.name == "__proto__") {
                    return None;
                }

                (Some(right), Vec::new())
            }
            _ => (None, self.record_fields(right, &mut lets)?),
        };

        for (field, value) in overrides {
            set_field(&mut fields, field, value);
        }

        let record = self.values.alloc(Value::Update { base, fields });
        let result = match &self.values[right] {
            Value::Building { .. } => self.values.alloc(Value::Building { record }),
            _ => record,
        };

        Some(self.wrap(lets, result))
    }
}
