use std::sync::Arc;

use rustc_hash::{FxHashMap, FxHashSet};

use crate::core::SkolemScope;
use crate::state::PatternVariable;
use crate::tree::{BinderId, LocalDeclarationId};

type Enclosing = Arc<[LocalDeclarationId]>;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum LocalVariable {
    Pattern(PatternVariable),
    Generated(BinderId),
    Declaration(LocalDeclarationId),
}

struct Binding {
    enclosing: Enclosing,
    mentioned: FxHashSet<SkolemScope>,
}

struct Reference {
    enclosing: Enclosing,
    variable: LocalVariable,
}

#[derive(Default)]
pub struct LocalFunctions {
    functions: FxHashSet<LocalDeclarationId>,
    signatures: FxHashMap<SkolemScope, Enclosing>,
    bindings: FxHashMap<LocalVariable, Binding>,
    references: Vec<Reference>,
}

impl LocalFunctions {
    pub fn insert_function(&mut self, function: LocalDeclarationId) {
        self.functions.insert(function);
    }

    pub fn insert_signature(&mut self, scope: SkolemScope, enclosing: &[LocalDeclarationId]) {
        self.signatures.insert(scope, Arc::from(enclosing));
    }

    pub fn insert_binding(
        &mut self,
        variable: LocalVariable,
        enclosing: &[LocalDeclarationId],
        mentioned: FxHashSet<SkolemScope>,
    ) {
        let binding = Binding { enclosing: Arc::from(enclosing), mentioned };
        self.bindings.entry(variable).or_insert(binding);
    }

    pub fn insert_reference(&mut self, variable: LocalVariable, enclosing: &[LocalDeclarationId]) {
        if self.innermost(enclosing).is_some() {
            let enclosing = Arc::from(enclosing);
            self.references.push(Reference { enclosing, variable });
        }
    }

    pub fn innermost(&self, enclosing: &[LocalDeclarationId]) -> Option<LocalDeclarationId> {
        enclosing.iter().rev().copied().find(|local| self.functions.contains(local))
    }

    pub fn generalised(&self) -> Generalised<'_> {
        let mut generalised = Generalised { locals: self, fixed: FxHashSet::default() };

        loop {
            let count = generalised.fixed.len();
            for reference in &self.references {
                generalised.fix_reference(reference);
            }

            if generalised.fixed.len() == count {
                return generalised;
            }
        }
    }
}

pub struct Generalised<'l> {
    locals: &'l LocalFunctions,
    fixed: FxHashSet<(LocalDeclarationId, SkolemScope)>,
}

impl Generalised<'_> {
    fn fix_reference(&mut self, Reference { enclosing, variable }: &Reference) {
        let locals = self.locals;

        let Some(Binding { enclosing: bound_within, mentioned }) = locals.bindings.get(variable)
        else {
            for &scope in locals.signatures.keys() {
                self.fix(enclosing, &[], scope);
            }
            return;
        };

        for &scope in mentioned {
            let is_generalised = match *variable {
                LocalVariable::Declaration(declaration) => self.generalises(declaration, scope),
                LocalVariable::Pattern(_) | LocalVariable::Generated(_) => false,
            };

            if !is_generalised {
                self.fix(enclosing, bound_within, scope);
            }
        }
    }

    fn fix(
        &mut self,
        enclosing: &[LocalDeclarationId],
        bound_within: &[LocalDeclarationId],
        scope: SkolemScope,
    ) {
        let functions = enclosing.iter().filter(|&local| self.locals.functions.contains(local));
        let functions = functions.filter(|&function| !bound_within.contains(function));
        self.fixed.extend(functions.map(|&function| (function, scope)));
    }

    fn generalises(&self, function: LocalDeclarationId, scope: SkolemScope) -> bool {
        let signature = self.locals.signatures.get(&scope);

        self.locals.functions.contains(&function)
            && signature.is_some_and(|enclosing| !enclosing.contains(&function))
            && !self.fixed.contains(&(function, scope))
    }

    pub fn is_generalised_within(&self, function: LocalDeclarationId, scope: SkolemScope) -> bool {
        let declaration = LocalVariable::Declaration(function);
        let enclosing =
            self.locals.bindings.get(&declaration).map_or(&[][..], |binding| &binding.enclosing);

        let mut functions = enclosing.iter().chain([&function]);
        functions.any(|&function| self.generalises(function, scope))
    }
}
