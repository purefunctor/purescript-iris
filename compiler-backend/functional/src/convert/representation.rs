use std::ops::ControlFlow;

use building_types::QueryResult;
use checking::core::Name;
use checking::tree::{CheckedTree, DataDeclaration, TermDeclarationKind, TypeDeclarationKind};
use checking::{Type, TypeId};
use files::FileId;
use indexing::TypeItemId;

use crate::tree::{ForeignSignature, Representation, UnboxedPrimitive};

use super::Context;

/// Bounds how many synonyms and newtypes one walk unwraps. Recursive synonyms are rejected by the
/// checker, but recursive newtypes such as `newtype Mu f = In (f (Mu f))` can unwrap forever, so
/// a walk that reaches this limit gives up with `Uniform`. Real wrapper chains are a few levels
/// deep, so the value is a generous ceiling rather than a derived bound.
const MAX_EXPANSIONS: u32 = 64;

#[derive(Clone, Copy)]
struct Argument {
    type_id: TypeId,
    environment: u32,
}

#[derive(Clone, Copy)]
struct Binding {
    environment: u32,
    name: Name,
    argument: Argument,
}

enum Head {
    Item { file_id: FileId, item_id: TypeItemId },
    Function,
    Opaque,
}

#[derive(Clone)]
struct Walk {
    current: TypeId,
    environment: u32,
    expansions: u32,
    pending: Vec<Argument>,
    bindings: Vec<Binding>,
}

impl Walk {
    fn new(type_id: TypeId) -> Walk {
        Walk {
            current: type_id,
            environment: 0,
            expansions: 0,
            pending: Vec::new(),
            bindings: Vec::new(),
        }
    }

    fn head(&mut self, queries: &impl checking::ExternalQueries) -> Head {
        loop {
            self.current = match *queries.lookup_type(self.current) {
                Type::Application(function, argument) => {
                    let environment = self.environment;
                    self.pending.push(Argument { type_id: argument, environment });
                    function
                }
                Type::KindApplication(function, _) => function,
                Type::Kinded(inner, _) => inner,
                Type::ConstraintOrigin(constraint, _) => constraint,
                Type::Rigid(name, ..) => {
                    let Some(argument) = self.lookup(name) else {
                        return Head::Opaque;
                    };
                    self.environment = argument.environment;
                    argument.type_id
                }
                Type::Constructor(file_id, item_id) | Type::Synonym(file_id, item_id) => {
                    return Head::Item { file_id, item_id };
                }
                Type::Function(..) => {
                    return Head::Function;
                }
                _ => {
                    return Head::Opaque;
                }
            };
        }
    }

    fn with_current(&self, type_id: TypeId) -> Walk {
        let mut walk = self.clone();
        walk.current = type_id;
        walk.pending.clear();
        walk
    }

    fn lookup(&self, name: Name) -> Option<Argument> {
        let bindings = self.bindings.iter().rev();
        let mut bindings = bindings.filter(|binding| binding.environment == self.environment);
        bindings.find(|binding| binding.name == name).map(|binding| binding.argument)
    }

    fn expand(
        &mut self,
        parameters: impl Iterator<Item = Name>,
        body: TypeId,
    ) -> ControlFlow<Representation> {
        self.expansions += 1;
        let environment = self.expansions;
        for name in parameters {
            let Some(argument) = self.pending.pop() else {
                return ControlFlow::Break(Representation::Uniform);
            };
            self.bindings.push(Binding { environment, name, argument });
        }
        self.environment = environment;
        self.current = body;
        ControlFlow::Continue(())
    }
}

impl<Q> Context<'_, Q>
where
    Q: checking::ExternalQueries,
{
    pub(super) fn optional_representation(
        &self,
        type_id: Option<TypeId>,
    ) -> QueryResult<Representation> {
        match type_id {
            Some(type_id) => self.representation(type_id),
            None => Ok(Representation::Uniform),
        }
    }

    pub(super) fn foreign_signature(&self, type_id: TypeId) -> QueryResult<ForeignSignature> {
        let mut walk = Walk::new(type_id);
        let mut parameters = Vec::new();
        while walk.expansions < MAX_EXPANSIONS {
            match *self.queries.lookup_type(walk.current) {
                Type::Forall(_, inner) | Type::Kinded(inner, _) => {
                    walk.current = inner;
                    continue;
                }
                Type::Constrained(_, inner) => {
                    parameters.push(Representation::Heap);
                    walk.current = inner;
                    continue;
                }
                _ => {}
            }

            let mut head = walk.clone();
            match head.head(self.queries) {
                Head::Function if head.pending.is_empty() => {
                    let Type::Function(argument, result) = *self.queries.lookup_type(head.current)
                    else {
                        unreachable!("invariant violated: a function head is not a function type");
                    };
                    parameters.push(self.representation_from(head.with_current(argument))?);
                    walk = head.with_current(result);
                }
                Head::Item { file_id, item_id }
                    if self.functional_core.known_thunk_types.contains(&(file_id, item_id)) =>
                {
                    let result = match head.pending.first().copied() {
                        Some(argument) => {
                            let mut result = head.with_current(argument.type_id);
                            result.environment = argument.environment;
                            self.representation_from(result)?
                        }
                        None => Representation::Uniform,
                    };
                    return Ok(ForeignSignature {
                        parameters: parameters.into(),
                        result,
                        effect: true,
                    });
                }
                Head::Item { file_id, item_id }
                    if let Some(&uncurried) =
                        self.functional_core.known_uncurried_types.get(&(file_id, item_id))
                        && head.pending.len() == uncurried.arguments =>
                {
                    let arguments = head.pending.iter().rev().take(uncurried.parameters);
                    for argument in arguments {
                        let mut parameter = head.with_current(argument.type_id);
                        parameter.environment = argument.environment;
                        parameters.push(self.representation_from(parameter)?);
                    }
                    let Some(&result) = head.pending.first() else {
                        unreachable!(
                            "invariant violated: an uncurried function type has no result"
                        );
                    };
                    let mut result_walk = head.with_current(result.type_id);
                    result_walk.environment = result.environment;
                    let result = self.representation_from(result_walk)?;
                    return Ok(ForeignSignature {
                        parameters: parameters.into(),
                        result,
                        effect: false,
                    });
                }
                Head::Item { file_id, item_id } => {
                    let checked = if file_id == self.file_id {
                        self.checked
                    } else {
                        &*self.queries.checked(file_id)?
                    };
                    let Some(synonym) = checked.synonyms.get(&item_id) else {
                        break;
                    };
                    let names = synonym.parameters.iter().map(|parameter| parameter.name);
                    if head.expand(names, synonym.expansion).is_break() {
                        break;
                    }
                    walk = head;
                }
                Head::Function | Head::Opaque => break,
            }
        }

        let result = self.representation_from(walk)?;
        Ok(ForeignSignature { parameters: parameters.into(), result, effect: false })
    }

    pub(super) fn representation(&self, type_id: TypeId) -> QueryResult<Representation> {
        self.representation_from(Walk::new(type_id))
    }

    fn representation_from(&self, mut walk: Walk) -> QueryResult<Representation> {
        while walk.expansions < MAX_EXPANSIONS {
            if let ControlFlow::Break(representation) = self.step(&mut walk)? {
                return Ok(representation);
            }
        }
        Ok(Representation::Uniform)
    }

    fn step(&self, walk: &mut Walk) -> QueryResult<ControlFlow<Representation>> {
        let representation = match walk.head(self.queries) {
            Head::Item { file_id, item_id } => {
                return self.unfold(walk, file_id, item_id);
            }
            Head::Function => Representation::Heap,
            Head::Opaque => Representation::Uniform,
        };
        Ok(ControlFlow::Break(representation))
    }

    fn unfold(
        &self,
        walk: &mut Walk,
        file_id: FileId,
        item_id: TypeItemId,
    ) -> QueryResult<ControlFlow<Representation>> {
        if file_id == self.checked_core.prim.prim_id {
            return Ok(ControlFlow::Break(self.primitive_representation(walk.current)));
        }
        if self.functional_core.known_thunk_types.contains(&(file_id, item_id)) {
            return Ok(ControlFlow::Break(Representation::Heap));
        }

        let checked =
            if file_id == self.file_id { self.checked } else { &*self.queries.checked(file_id)? };

        if let Some(synonym) = checked.synonyms.get(&item_id) {
            let parameters = synonym.parameters.iter().map(|parameter| parameter.name);
            return Ok(walk.expand(parameters, synonym.expansion));
        }

        let tree = &checked.tree;
        let declaration = tree.lookup_type_declaration(item_id);
        let representation = match declaration.map(|declaration| &tree[declaration].declaration) {
            Some(TypeDeclarationKind::Data(_)) => Representation::Heap,
            Some(TypeDeclarationKind::Newtype(data)) => {
                let Some(field) = newtype_field(tree, data) else {
                    return Ok(ControlFlow::Break(Representation::Uniform));
                };
                let parameters = data.parameters.iter();
                let parameters =
                    parameters.map(|&binder| self.queries.lookup_forall_binder(binder).name);
                return Ok(walk.expand(parameters, field));
            }
            Some(TypeDeclarationKind::Class(_)) | None => Representation::Uniform,
        };
        Ok(ControlFlow::Break(representation))
    }

    fn primitive_representation(&self, type_id: TypeId) -> Representation {
        let prim = &self.checked_core.prim;
        if type_id == prim.int {
            Representation::Unboxed(UnboxedPrimitive::Int)
        } else if type_id == prim.number {
            Representation::Unboxed(UnboxedPrimitive::Number)
        } else if type_id == prim.boolean {
            Representation::Unboxed(UnboxedPrimitive::Boolean)
        } else if type_id == prim.char {
            Representation::Unboxed(UnboxedPrimitive::Char)
        } else if [prim.string, prim.array, prim.record, prim.function].contains(&type_id) {
            Representation::Heap
        } else {
            Representation::Uniform
        }
    }
}

fn newtype_field(tree: &CheckedTree, data: &DataDeclaration) -> Option<TypeId> {
    let [constructor] = data.constructors.as_ref() else {
        return None;
    };
    let TermDeclarationKind::Constructor(constructor) = &tree[*constructor].kind else {
        return None;
    };
    let [field] = constructor.arguments.as_ref() else {
        return None;
    };
    Some(*field)
}
