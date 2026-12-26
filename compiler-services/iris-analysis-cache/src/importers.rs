use std::borrow::Borrow;
use std::hash::Hash;

use files::FileId;
use rustc_hash::{FxHashMap, FxHashSet};

pub struct ImportersCache<Module> {
    imports: FxHashMap<FileId, Vec<Module>>,
    importers: FxHashMap<Module, Vec<FileId>>,
}

impl<Module> Default for ImportersCache<Module> {
    fn default() -> Self {
        Self { imports: FxHashMap::default(), importers: FxHashMap::default() }
    }
}

impl<Module> ImportersCache<Module>
where
    Module: Clone + Ord + Hash,
{
    pub fn invalidate(&mut self, file_id: FileId) {
        let Some(imports) = self.imports.remove(&file_id) else { return };

        for module in imports {
            if let Some(importers) = self.importers.get_mut(&module) {
                importers.retain(|&importer| importer != file_id);
                if importers.is_empty() {
                    self.importers.remove(&module);
                }
            }
        }
    }

    pub fn refresh<Files, Imports, Error>(
        &mut self,
        files: impl Fn() -> Files,
        imports: Imports,
    ) -> Result<(), Error>
    where
        Files: Iterator<Item = FileId>,
        Imports: Fn(FileId) -> Result<Vec<Module>, Error>,
    {
        let mut source_count = 0;
        for file_id in files() {
            source_count += 1;
            if self.imports.contains_key(&file_id) {
                continue;
            }

            let mut modules = imports(file_id)?;
            modules.sort_unstable();
            modules.dedup();

            for module in &modules {
                let importers = self.importers.entry(module.clone()).or_default();
                let index = importers.partition_point(|&importer| importer < file_id);
                importers.insert(index, file_id);
            }
            self.imports.insert(file_id, modules);
        }

        if self.imports.len() != source_count {
            let current = files().collect::<FxHashSet<_>>();
            let removed = self.imports.keys().filter(|file_id| !current.contains(file_id));
            for file_id in removed.copied().collect::<Vec<_>>() {
                self.invalidate(file_id);
            }
        }

        #[cfg(debug_assertions)]
        {
            let mut expected = FxHashMap::<Module, Vec<FileId>>::default();
            for file_id in files() {
                for module in imports(file_id)? {
                    expected.entry(module).or_default().push(file_id);
                }
            }
            for importers in expected.values_mut() {
                importers.sort_unstable();
                importers.dedup();
            }
            assert!(self.importers == expected, "invariant violated: stale importers cache");
        }

        Ok(())
    }

    pub fn importers<Key>(&self, module: &Key) -> &[FileId]
    where
        Module: Borrow<Key>,
        Key: Eq + Hash + ?Sized,
    {
        self.importers.get(module).map_or(&[], Vec::as_slice)
    }
}
