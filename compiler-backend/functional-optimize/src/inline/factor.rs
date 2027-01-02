use std::sync::Arc;

use files::FileId;
use functional::optimize::{call, reachable_expressions};
use functional::tree::{
    Declaration, DeclarationKind, Expression, ExpressionId, ExpressionKind, Global, InlineBody,
    InlineSummary, Literal, Module, Parameter, PatternKind, RecordField, Representation,
    SynthesizedEvidence,
};
use itertools::Itertools;
use rustc_hash::FxHashMap;
use smol_str::format_smolstr;

use crate::inline::{Context, ConversionResult, imported, value_roots};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Symbol,
    Trivial,
    Value,
}

pub fn factor_evidence<Q>(
    context: &mut Context<'_, Q>,
    declarations: &mut Vec<Declaration>,
    imports: &FxHashMap<FileId, Option<Arc<Module>>>,
) -> ConversionResult<()>
where
    Q: checking::ExternalQueries,
{
    let reachable = reachable_expressions(&context.builder.storage, value_roots(declarations));
    let mut shapes = FxHashMap::default();
    for id in reachable.iter() {
        let Some((head, arguments, true)) = call(&context.builder.storage, id) else { continue };
        let ExpressionKind::Global { global } = &context.builder.storage[head].kind else {
            continue;
        };
        let Some(file) = imported(global.id, context.file_id) else { continue };
        let Some(module) = imports.get(&file).and_then(Option::as_ref) else { continue };

        let Some(InlineSummary { arity, body: InlineBody::Dictionary(_) }) =
            module.inline.get(&global.id)
        else {
            continue;
        };
        if arguments.len() != *arity {
            continue;
        }

        let slots =
            arguments.iter().map(|argument| match &context.builder.storage[*argument].kind {
                ExpressionKind::SynthesizedEvidence {
                    evidence: SynthesizedEvidence::IsSymbol(_),
                } => Slot::Symbol,
                ExpressionKind::TrivialEvidence => Slot::Trivial,
                _ => Slot::Value,
            });
        let slots = slots.collect_vec();
        if slots.contains(&Slot::Symbol) {
            let site = (id, head, arguments.into_owned());
            shapes.entry((global.id, slots)).or_insert_with(Vec::new).push(site);
        }
    }

    let shapes = shapes.into_iter().filter_map(|((_, slots), sites)| {
        if sites.len() < 6 {
            return None;
        }

        let &(first, function, _) = sites.first()?;
        Some((first, function, slots, sites))
    });
    let mut shapes = shapes.collect_vec();
    shapes.sort_by_key(|(first, ..)| *first);

    for (_, function, slots, sites) in shapes {
        let global = context.builder.fresh_generated_global(format_smolstr!(
            "$build{}",
            context.builder.next_generated_global
        ))?;
        let mut parameters = Vec::new();
        let mut arguments = Vec::new();
        for slot in &slots {
            if *slot == Slot::Trivial {
                arguments.push(context.builder.expression(ExpressionKind::TrivialEvidence));
                continue;
            }

            let parameter = context.builder.fresh_parameter("arg".into(), Representation::Heap)?;
            let value = context
                .builder
                .expression(ExpressionKind::Local { parameter: Parameter::clone(&parameter) });
            parameters.push(context.builder.pattern(PatternKind::Variable(parameter)));
            arguments.push(if *slot == Slot::Symbol {
                symbol_record(context, value)
            } else {
                value
            });
        }

        let body = context.builder.expression(ExpressionKind::Application {
            function,
            arguments: arguments.into(),
            synthetic: true,
        });
        let factory = context.builder.expression(ExpressionKind::UncurriedAbstraction {
            parameters: parameters.into(),
            body,
        });
        let function =
            context.builder.expression(ExpressionKind::Global { global: Global::clone(&global) });

        for (id, _, supplied) in sites {
            let mut arguments = Vec::new();

            for (argument, slot) in supplied.into_iter().zip(&slots) {
                match slot {
                    Slot::Trivial => (),
                    Slot::Value => arguments.push(argument),
                    Slot::Symbol => {
                        let ExpressionKind::SynthesizedEvidence {
                            evidence: SynthesizedEvidence::IsSymbol(symbol),
                        } = &context.builder.storage[argument].kind
                        else {
                            unreachable!("invariant violated: symbol slot has no IsSymbol evidence")
                        };

                        let literal = Literal::String(symbol.clone());
                        let origin = context.builder.storage[argument].origin;
                        let kind = ExpressionKind::Literal { literal };
                        arguments.push(
                            context
                                .builder
                                .storage
                                .allocate_expression(Expression { kind, origin }),
                        );
                    }
                }
            }

            context.builder.storage.replace_expression_kind(
                id,
                ExpressionKind::UncurriedApplication {
                    function,
                    arguments: arguments.into(),
                    synthetic: true,
                },
            );
        }

        declarations.push(Declaration {
            global,
            exported: false,
            recursive_group: None,
            kind: DeclarationKind::Value(factory),
            origin: None,
        });
    }

    let reachable = reachable_expressions(&context.builder.storage, value_roots(declarations));
    let symbols = reachable.iter().filter_map(|id| match &context.builder.storage[id].kind {
        ExpressionKind::SynthesizedEvidence { evidence: SynthesizedEvidence::IsSymbol(symbol) } => {
            Some((id, symbol.clone()))
        }
        _ => None,
    });
    let symbols = symbols.collect_vec();
    if symbols.len() < 4 {
        return Ok(());
    }

    let global = context.builder.fresh_generated_global("$symbol".into())?;
    let parameter = context.builder.fresh_parameter("name".into(), Representation::Heap)?;
    let value = context
        .builder
        .expression(ExpressionKind::Local { parameter: Parameter::clone(&parameter) });
    let record = symbol_record(context, value);
    let factory = context.builder.parameter_abstraction([parameter], record);
    let function =
        context.builder.expression(ExpressionKind::Global { global: Global::clone(&global) });

    for (id, symbol) in symbols {
        let kind = ExpressionKind::Literal { literal: Literal::String(symbol) };
        let origin = context.builder.storage[id].origin;
        let argument = context.builder.storage.allocate_expression(Expression { kind, origin });
        let kind = ExpressionKind::Application {
            function,
            arguments: Arc::from([argument]),
            synthetic: true,
        };
        context.builder.storage.replace_expression_kind(id, kind);
    }

    declarations.push(Declaration {
        global,
        exported: false,
        recursive_group: None,
        kind: DeclarationKind::Value(factory),
        origin: None,
    });

    Ok(())
}

fn symbol_record<Q>(context: &mut Context<'_, Q>, value: ExpressionId) -> ExpressionId
where
    Q: checking::ExternalQueries,
{
    let proxy = context.builder.pattern(PatternKind::Wildcard);
    let expression = context.builder.abstraction(vec![proxy], value);
    let field = context.builder.label_field("reflectSymbol".into());
    let fields = Arc::from([RecordField { field, expression }]);
    context.builder.expression(ExpressionKind::Record { fields })
}
