use parking_lot::RwLock;
use rustc_hash::FxBuildHasher;
use string_interner::backend::BucketBackend;
use string_interner::symbol::SymbolU32;
use string_interner::{StringInterner, Symbol};

/// A stable ID for module names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModuleNameId(SymbolU32);

impl Symbol for ModuleNameId {
    fn try_from_usize(index: usize) -> Option<ModuleNameId> {
        SymbolU32::try_from_usize(index).map(ModuleNameId)
    }

    fn to_usize(self) -> usize {
        SymbolU32::to_usize(self.0)
    }
}

pub struct ModuleNameInterner(RwLock<StringInterner<BucketBackend<ModuleNameId>, FxBuildHasher>>);

impl Default for ModuleNameInterner {
    fn default() -> ModuleNameInterner {
        ModuleNameInterner(RwLock::new(StringInterner::new()))
    }
}

impl ModuleNameInterner {
    pub fn intern(&self, name: &str) -> ModuleNameId {
        self.lookup(name).unwrap_or_else(|| self.insert(name))
    }

    #[cold]
    fn insert(&self, name: &str) -> ModuleNameId {
        self.0.write().get_or_intern(name)
    }

    #[inline]
    pub fn lookup(&self, name: &str) -> Option<ModuleNameId> {
        self.0.read().get(name)
    }
}
