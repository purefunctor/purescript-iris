//! Package source directories and dependency names derived from manifests.
//!
//! Spago hard-codes `src/**/*.purs` for library sources and adds `test/**/*.purs` when test
//! builds are enabled. Nothing here touches the filesystem.

use std::path::PathBuf;

use smol_str::SmolStr;

use super::manifest::Package;

/// Library source directory within a package.
pub const SRC_DIRECTORY: &str = "src";

/// Test source directory within a package.
pub const TEST_DIRECTORY: &str = "test";

/// File pattern matched within every source directory.
pub const PURS_GLOB: &str = "**/*.purs";

/// Library and test source directories of a package: `src` and `test`.
pub fn package_source_directories() -> [PathBuf; 2] {
    [PathBuf::from(SRC_DIRECTORY), PathBuf::from(TEST_DIRECTORY)]
}

impl Package {
    /// Names of the package library dependencies.
    pub fn core_dependency_names(&self) -> impl Iterator<Item = &SmolStr> + '_ {
        self.dependencies.iter().map(|dependency| &dependency.name)
    }

    /// Names of the package test dependencies.
    pub fn test_dependency_names(&self) -> impl Iterator<Item = &SmolStr> + '_ {
        self.test
            .iter()
            .flat_map(|test| test.dependencies.iter())
            .map(|dependency| &dependency.name)
    }
}
