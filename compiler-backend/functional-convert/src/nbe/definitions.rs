use std::collections::hash_map::Entry;
use std::sync::Arc;

use building_types::QueryError;
use files::FileId;
use functional::tree::{Declaration, GlobalId, Module};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::Context;
use crate::inline::Directives;
use crate::nbe::file;

pub struct Definitions<'a> {
    pub local: &'a [Declaration],
    pub directives: &'a Directives<'a>,
    pub closure_uses: &'a FxHashMap<GlobalId, usize>,
    pub modules: FxHashMap<FileId, Option<Arc<Module>>>,
    pub foreign: FxHashSet<GlobalId>,
    pub error: Option<QueryError>,
    indices: FxHashMap<GlobalId, usize>,
}

fn indices(declarations: &[Declaration]) -> impl Iterator<Item = (GlobalId, usize)> {
    declarations.iter().enumerate().map(|(index, declaration)| (declaration.global.id, index))
}

impl<'a> Definitions<'a> {
    pub fn new(
        local: &'a [Declaration],
        directives: &'a Directives<'a>,
        closure_uses: &'a FxHashMap<GlobalId, usize>,
    ) -> Definitions<'a> {
        Definitions {
            local,
            directives,
            closure_uses,
            modules: FxHashMap::default(),
            foreign: FxHashSet::default(),
            error: None,
            indices: indices(local).collect(),
        }
    }

    pub fn local_declaration(&self, id: GlobalId) -> Option<&Declaration> {
        self.local.get(*self.indices.get(&id)?)
    }

    pub fn module<Q>(&mut self, context: &Context<'_, Q>, id: FileId) -> Option<&Arc<Module>>
    where
        Q: crate::ExternalQueries,
    {
        match self.modules.entry(id) {
            Entry::Occupied(entry) => entry.into_mut().as_ref(),
            Entry::Vacant(_) if context.module_is_virtual(id) => None,
            Entry::Vacant(entry) => {
                let result = context.queries.functional(id).map_err(|e| self.error = Some(e));
                let module = result.ok()?.ok();
                if let Some(module) = &module {
                    self.indices.extend(indices(&module.declarations));
                }

                entry.insert(module).as_ref()
            }
        }
    }

    pub fn resolve<Q>(
        &mut self,
        context: &Context<'_, Q>,
        id: GlobalId,
    ) -> Option<(&Declaration, Option<&Arc<Module>>)>
    where
        Q: crate::ExternalQueries,
    {
        if file(id) == context.file_id {
            return Some((self.local_declaration(id)?, None));
        }

        self.module(context, file(id))?;
        let module = self.modules.get(&file(id))?.as_ref()?;
        let declaration = module.declarations.get(*self.indices.get(&id)?)?;
        Some((declaration, Some(module)))
    }
}
