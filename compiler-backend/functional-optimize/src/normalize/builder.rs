use functional::tree::{Field, Literal, Representation};

use crate::normalize::apply::Spine;
use crate::normalize::{Evaluator, KnownTerm, LocalBinding, Value, ValueId};

type Fields = Vec<(Field, ValueId)>;

fn position(fields: &[(Field, ValueId)], name: &str) -> Option<usize> {
    fields.iter().position(|(field, _)| field.name == name)
}

fn set_field(fields: &mut Fields, field: Field, value: ValueId) {
    match fields.iter_mut().find(|(key, _)| key.name == field.name) {
        Some((_, current)) => *current = value,
        None => fields.push((field, value)),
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
            Some((record, _)) if self.values[record].fields().is_some() => {
                let fields = self.record_fields(record, &mut lets)?;
                self.values.alloc(Value::Update { base: None, fields })
            }
            Some((_, copy)) => {
                self.capture(copy, "record", Representation::Heap, origin, &mut lets)?
            }
        };

        let start = self.values.alloc(Value::Building { record: start });
        let result = self.apply(builder, Spine::curried(&[start]))?;
        let result = self.strict(result, "result", Representation::Heap, origin, &mut lets)?;
        let Value::Building { record } = &self.values[result] else { return None };

        self.candidate.progress.built_record = true;
        Some(self.wrap(lets, *record))
    }

    fn record_fields(&mut self, record: ValueId, lets: &mut Vec<LocalBinding>) -> Option<Fields> {
        let record = self.collect_lets(record, lets);
        let mut fields = self.values[record].fields()?.to_vec();
        self.strict_fields(&mut fields, self.call_origin, lets)?;
        Some(fields)
    }

    fn record_label(&self, key: ValueId) -> Option<Field> {
        let Value::Literal { literal: Literal::String(text), .. } = &self.values[key] else {
            return None;
        };

        let name = text.to_utf8().ok()?;
        Some(self.context.builder.label_field(name.into()))
    }

    pub fn record_operation(&mut self, known: KnownTerm, arguments: &[ValueId]) -> Option<ValueId> {
        let [key, rest @ .., record] = arguments else { return None };
        let field = self.record_label(*key)?;
        let origin = self.call_origin;
        let mut lets = Vec::new();

        let result = match (known, rest) {
            (KnownTerm::RecordUnsafeUnsafeSet, [value]) => {
                let value =
                    self.strict(*value, &field.name, Representation::Uniform, origin, &mut lets)?;
                let mut fields = self.record_fields(*record, &mut lets)?;
                set_field(&mut fields, field, value);
                self.values.alloc(Value::Record { fields })
            }
            (KnownTerm::RecordUnsafeUnsafeHas, []) => {
                let fields = self.record_fields(*record, &mut lets)?;
                let literal = Literal::Boolean(position(&fields, &field.name).is_some());
                self.values.alloc(Value::Literal { literal, origin })
            }
            (KnownTerm::RecordUnsafeUnsafeDelete, []) => {
                let mut fields = self.record_fields(*record, &mut lets)?;
                fields.retain(|(key, _)| key.name != field.name);
                self.values.alloc(Value::Record { fields })
            }
            _ => return None,
        };

        Some(self.wrap(lets, result))
    }

    pub fn builder_step(&mut self, known: KnownTerm, arguments: &[ValueId]) -> Option<ValueId> {
        let [key, rest @ .., record] = arguments else { return None };
        let Value::Building { record } = self.values[*record] else { return None };

        let field = self.record_label(*key)?;
        let fields = match &self.values[record] {
            Value::Update { base: None, fields } => Some(fields.clone()),
            Value::Local { .. } => None,
            _ => return None,
        };
        let origin = self.call_origin;
        let mut lets = Vec::new();

        let value = match (known, rest) {
            (KnownTerm::RecordBuilderUnsafeInsert, [value]) => *value,
            (KnownTerm::RecordBuilderUnsafeModify, [function]) => {
                let current = match &fields {
                    Some(fields) => {
                        let (_, value) = fields.iter().find(|(key, _)| key.name == field.name)?;
                        *value
                    }
                    None => self.project(record, &field)?,
                };

                let function =
                    self.strict(*function, "modify", Representation::Heap, origin, &mut lets)?;
                self.apply(function, Spine::curried(&[current]))?
            }
            (KnownTerm::RecordBuilderUnsafeDelete, [])
            | (KnownTerm::RecordBuilderUnsafeRename, [_]) => {
                let mut fields = fields?;
                let index = position(&fields, &field.name)?;
                let (_, value) = fields.remove(index);

                if let [to] = rest {
                    let to = self.record_label(*to)?;
                    if field.name == to.name || position(&fields, &to.name).is_some() {
                        return None;
                    }

                    fields.push((to, value));
                }

                let record = self.values.alloc(Value::Update { base: None, fields });
                return Some(self.values.alloc(Value::Building { record }));
            }
            _ => return None,
        };

        let result = match fields {
            Some(mut fields) => {
                let value =
                    self.strict(value, &field.name, Representation::Uniform, origin, &mut lets)?;
                set_field(&mut fields, field, value);
                self.values.alloc(Value::Update { base: None, fields })
            }
            None => self.write_field(record, field, value, &mut lets)?,
        };

        let result = self.values.alloc(Value::Building { record: result });
        Some(self.wrap(lets, result))
    }

    fn write_field(
        &mut self,
        record: ValueId,
        field: Field,
        value: ValueId,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<ValueId> {
        let write = self.values.alloc(Value::Write { record, field, value });
        self.capture(write, "record", Representation::Heap, self.call_origin, lets)
    }

    pub fn union_records(&mut self, left: ValueId, right: ValueId) -> Option<ValueId> {
        let mut lets = Vec::new();
        let overrides = self.record_fields(left, &mut lets)?;

        if let Value::Building { mut record } = self.values[right]
            && matches!(self.values[record], Value::Local { .. })
        {
            for (field, value) in overrides {
                record = self.write_field(record, field, value, &mut lets)?;
            }

            let result = self.values.alloc(Value::Building { record });
            return Some(self.wrap(lets, result));
        }

        let (base, mut fields) = match &self.values[right] {
            Value::Building { record } => (None, self.record_fields(*record, &mut lets)?),
            Value::Global { global } => {
                let record = self.unfold(&global.clone(), 0)?;
                let Value::Record { .. } = &self.values[record] else { return None };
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
