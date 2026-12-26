use std::sync::Arc;

use files::FileId;
use radix_trie::Trie;
use rustc_hash::FxHashMap;

pub struct SymbolsCache<T, const MAX_BYTES: usize> {
    queries: Trie<String, Arc<QuerySymbols<T>>>,
    cached_bytes: usize,
    invalidated: FxHashMap<FileId, u64>,
    revision: u64,
}

impl<T, const MAX_BYTES: usize> Default for SymbolsCache<T, MAX_BYTES> {
    fn default() -> Self {
        Self {
            queries: Trie::new(),
            cached_bytes: 0,
            invalidated: FxHashMap::default(),
            revision: 0,
        }
    }
}

impl<T, const MAX_BYTES: usize> SymbolsCache<T, MAX_BYTES> {
    pub fn invalidate(&mut self, file_id: FileId) {
        self.revision += 1;
        self.invalidated.insert(file_id, self.revision);
    }

    pub fn query<Files, Build, Refine, Error>(
        &mut self,
        files: impl Fn() -> Files,
        query: &str,
        build: Build,
        refine: Refine,
    ) -> Result<Arc<QuerySymbols<T>>, Error>
    where
        T: PartialEq,
        Files: Iterator<Item = FileId>,
        Build: Fn(FileId) -> Result<Vec<T>, Error>,
        Refine: Fn(&Arc<[T]>) -> Arc<[T]>,
    {
        let exact = self.queries.get(query);
        let entry = if let Some(current) = exact.filter(|entry| entry.revision == self.revision) {
            Arc::clone(current)
        } else {
            let previous = exact.or_else(|| self.queries.get_ancestor_value(query));
            let previous_files: FxHashMap<_, _> = previous
                .into_iter()
                .flat_map(|entry| entry.files.iter().map(|(file, symbols)| (*file, symbols)))
                .collect();

            let mut matches = Vec::new();
            let mut bytes = query.len() + size_of::<QuerySymbols<T>>();
            for file_id in files() {
                let invalidated = self.invalidated.get(&file_id).copied().unwrap_or_default();
                let symbols = if previous.is_some_and(|entry| entry.revision >= invalidated) {
                    let Some(symbols) = previous_files.get(&file_id) else { continue };
                    if exact.is_some() { Arc::clone(symbols) } else { refine(symbols) }
                } else {
                    build(file_id)?.into()
                };

                if !symbols.is_empty() {
                    bytes += size_of_val(&*symbols) + size_of::<(FileId, Arc<[T]>)>();
                    matches.push((file_id, symbols));
                }
            }

            let entry = Arc::new(QuerySymbols { revision: self.revision, files: matches, bytes });
            if bytes <= MAX_BYTES {
                self.cached_bytes -= exact.map_or(0, |entry| entry.bytes);
                if self.cached_bytes + bytes > MAX_BYTES {
                    self.queries = Trie::new();
                    self.cached_bytes = 0;
                    self.invalidated.clear();
                }

                self.cached_bytes += bytes;
                self.queries.insert(query.to_string(), Arc::clone(&entry));
            }
            entry
        };

        #[cfg(debug_assertions)]
        {
            let mut expected = Vec::new();
            for file_id in files() {
                expected.extend(build(file_id)?);
            }
            assert!(
                entry.iter().eq(&expected),
                "invariant violated: stale workspace symbols cache"
            );
        }

        Ok(entry)
    }
}

pub struct QuerySymbols<T> {
    revision: u64,
    files: Vec<(FileId, Arc<[T]>)>,
    bytes: usize,
}

impl<T> QuerySymbols<T> {
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.files.iter().flat_map(|(_, symbols)| symbols.iter())
    }
}
