use functional::tree::{LocalId, Parameter};
use la_arena::Arena;
use rustc_hash::FxHashMap;

use crate::normalize::{Lambda, Value, ValueId};

pub struct TailWorker<'a> {
    parameters: &'a [Parameter],
    initial: ValueId,
    body: ValueId,
    calls: Vec<ValueId>,
}

pub fn tail_worker<'a>(
    values: &'a Arena<Value>,
    uses: &FxHashMap<LocalId, usize>,
    worker: ValueId,
) -> Option<TailWorker<'a>> {
    let Value::Recursive { binding, body: entry } = &values[worker] else { return None };
    let Value::Lambda { parameters, body, kind: Lambda::Curried } = &values[binding.value] else {
        return None;
    };

    let target = binding.parameter.id;
    let arity = parameters.len();
    let mut entry = *entry;
    let mut remaining = arity;
    let initial = loop {
        let Value::Call { function, arguments, uncurried: false, .. } = &values[entry] else {
            return None;
        };

        let first = *arguments.first()?;
        remaining = remaining.checked_sub(arguments.len())?;
        if values[*function].is_local(target) {
            break first;
        }

        entry = *function;
    };

    let mut pending = vec![*body];
    let mut calls = Vec::new();
    while let Some(id) = pending.pop() {
        match &values[id] {
            Value::Branch { then, else_, .. } => pending.extend([*then, *else_]),
            Value::Case { arms, .. } => pending.extend(arms.iter().map(|(_, body, _)| *body)),
            Value::Let { body, .. } => pending.push(*body),
            Value::Call { function, arguments, uncurried: false, .. }
                if values[*function].is_local(target) && arguments.len() == arity =>
            {
                calls.push(id);
            }
            _ => (),
        }
    }

    let uses = uses.get(&target)?;
    if calls.is_empty() || *uses != calls.len() + 1 {
        return None;
    }

    Some(TailWorker { parameters, initial, body: *body, calls })
}

pub fn merge_worker(
    values: &mut Arena<Value>,
    uses: &mut FxHashMap<LocalId, usize>,
    outer: &Parameter,
    worker: ValueId,
) -> bool {
    let Value::Lambda { parameters, body, kind: Lambda::Curried } = &values[worker] else {
        return false;
    };
    let [state, rest @ ..] = parameters.as_slice() else { return false };
    let Some(TailWorker { parameters: [next], initial, body, calls }) =
        tail_worker(values, uses, *body)
    else {
        return false;
    };

    if !values[initial].is_local(state.id)
        || state.representation != next.representation
        || uses.get(&state.id) != Some(&1)
    {
        return false;
    }

    let parameters = std::iter::once(next).chain(rest).cloned().collect::<Vec<_>>();
    *uses.entry(outer.id).or_default() += calls.len();

    let function = values.alloc(Value::Local { parameter: outer.clone(), origin: None });
    let extra = parameters.iter().skip(1).map(|parameter| {
        *uses.entry(parameter.id).or_default() += calls.len();
        values.alloc(Value::Local { parameter: parameter.clone(), origin: None })
    });
    let extra = extra.collect::<Vec<_>>();

    for id in calls {
        if let Value::Call { function: callee, arguments, .. } = &mut values[id] {
            *callee = function;
            arguments.extend_from_slice(&extra);
        }
    }

    values[worker] = Value::Lambda { parameters, body, kind: Lambda::Curried };
    true
}
