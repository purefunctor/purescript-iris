use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use functional::tree::Module;
use serde::Deserialize;
use smol_str::SmolStr;
use thiserror::Error;

use crate::header::foreign_header;

const BUNDLED_MANIFEST: &str = include_str!("../foreign/iris.toml");

const BUNDLED_SOURCES: &[(&str, &str)] = &[
    ("Control.Apply.c", include_str!("../foreign/Control.Apply.c")),
    ("Control.Bind.c", include_str!("../foreign/Control.Bind.c")),
    ("Control.Extend.c", include_str!("../foreign/Control.Extend.c")),
    ("Control.Monad.ST.Internal.c", include_str!("../foreign/Control.Monad.ST.Internal.c")),
    ("Control.Monad.ST.Uncurried.c", include_str!("../foreign/Control.Monad.ST.Uncurried.c")),
    ("Data.Array.c", include_str!("../foreign/Data.Array.c")),
    ("Data.Array.NonEmpty.Internal.c", include_str!("../foreign/Data.Array.NonEmpty.Internal.c")),
    ("Data.Array.ST.c", include_str!("../foreign/Data.Array.ST.c")),
    ("Data.Array.ST.Partial.c", include_str!("../foreign/Data.Array.ST.Partial.c")),
    ("Data.Bounded.c", include_str!("../foreign/Data.Bounded.c")),
    ("Data.DateTime.c", include_str!("../foreign/Data.DateTime.c")),
    ("Data.Enum.c", include_str!("../foreign/Data.Enum.c")),
    ("Data.Eq.c", include_str!("../foreign/Data.Eq.c")),
    ("Data.EuclideanRing.c", include_str!("../foreign/Data.EuclideanRing.c")),
    ("Data.Foldable.c", include_str!("../foreign/Data.Foldable.c")),
    ("Data.Function.Uncurried.c", include_str!("../foreign/Data.Function.Uncurried.c")),
    ("Data.Functor.c", include_str!("../foreign/Data.Functor.c")),
    ("Data.FunctorWithIndex.c", include_str!("../foreign/Data.FunctorWithIndex.c")),
    ("Data.HeytingAlgebra.c", include_str!("../foreign/Data.HeytingAlgebra.c")),
    ("Data.Int.Bits.c", include_str!("../foreign/Data.Int.Bits.c")),
    ("Data.Int.c", include_str!("../foreign/Data.Int.c")),
    ("Data.Lazy.c", include_str!("../foreign/Data.Lazy.c")),
    ("Data.Number.c", include_str!("../foreign/Data.Number.c")),
    ("Data.Number.Format.c", include_str!("../foreign/Data.Number.Format.c")),
    ("Data.Ord.c", include_str!("../foreign/Data.Ord.c")),
    ("Data.Semigroup.c", include_str!("../foreign/Data.Semigroup.c")),
    ("Data.Show.c", include_str!("../foreign/Data.Show.c")),
    ("Data.Show.Generic.c", include_str!("../foreign/Data.Show.Generic.c")),
    ("Data.String.CodePoints.c", include_str!("../foreign/Data.String.CodePoints.c")),
    ("Data.String.CodeUnits.c", include_str!("../foreign/Data.String.CodeUnits.c")),
    ("Data.String.Common.c", include_str!("../foreign/Data.String.Common.c")),
    ("Data.String.Common.Case.c", include_str!("../foreign/Data.String.Common.Case.c")),
    ("Data.String.Regex.c", include_str!("../foreign/Data.String.Regex.c")),
    ("Data.String.Unsafe.c", include_str!("../foreign/Data.String.Unsafe.c")),
    ("Data.Traversable.c", include_str!("../foreign/Data.Traversable.c")),
    ("Data.Unfoldable.c", include_str!("../foreign/Data.Unfoldable.c")),
    ("Data.Unfoldable1.c", include_str!("../foreign/Data.Unfoldable1.c")),
    ("Effect.c", include_str!("../foreign/Effect.c")),
    ("Effect.Aff.c", include_str!("../foreign/Effect.Aff.c")),
    ("Effect.Console.c", include_str!("../foreign/Effect.Console.c")),
    ("Effect.Exception.c", include_str!("../foreign/Effect.Exception.c")),
    ("Effect.Random.c", include_str!("../foreign/Effect.Random.c")),
    ("Effect.Ref.c", include_str!("../foreign/Effect.Ref.c")),
    ("Effect.Uncurried.c", include_str!("../foreign/Effect.Uncurried.c")),
    ("Foreign.Object.c", include_str!("../foreign/Foreign.Object.c")),
    ("Foreign.Object.h", include_str!("../foreign/Foreign.Object.h")),
    ("JSON.c", include_str!("../foreign/JSON.c")),
    ("Partial.c", include_str!("../foreign/Partial.c")),
    ("Partial.Unsafe.c", include_str!("../foreign/Partial.Unsafe.c")),
    ("Record.Builder.c", include_str!("../foreign/Record.Builder.c")),
    ("Record.Unsafe.c", include_str!("../foreign/Record.Unsafe.c")),
    ("Record.Unsafe.Union.c", include_str!("../foreign/Record.Unsafe.Union.c")),
    ("Test.Assert.c", include_str!("../foreign/Test.Assert.c")),
    ("Test.QuickCheck.Gen.c", include_str!("../foreign/Test.QuickCheck.Gen.c")),
    ("cutils.h", include_str!("../foreign/quickjs-ng/cutils.h")),
    ("libregexp.c", include_str!("../foreign/quickjs-ng/libregexp.c")),
    ("libregexp.h", include_str!("../foreign/quickjs-ng/libregexp.h")),
    ("libregexp-opcode.h", include_str!("../foreign/quickjs-ng/libregexp-opcode.h")),
    ("libunicode.c", include_str!("../foreign/quickjs-ng/libunicode.c")),
    ("libunicode.h", include_str!("../foreign/quickjs-ng/libunicode.h")),
    ("libunicode-table.h", include_str!("../foreign/quickjs-ng/libunicode-table.h")),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Linux,
    Macos,
}

impl Platform {
    pub fn host() -> Option<Platform> {
        if cfg!(target_os = "linux") {
            Some(Platform::Linux)
        } else if cfg!(target_os = "macos") {
            Some(Platform::Macos)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Provider {
    Bundled,
    Package { name: SmolStr, manifest: PathBuf },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForeignSource {
    Bundled { name: &'static str, contents: &'static str },
    File(PathBuf),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ForeignBuild {
    pub sources: Vec<ForeignSource>,
    pub pkg_config: Vec<String>,
    pub compile: Vec<String>,
    pub link: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignEntry {
    pub provider: Provider,
    pub build: ForeignBuild,
    pub consumes: BTreeMap<SmolStr, Vec<u32>>,
}

impl ForeignEntry {
    pub fn manifest(&self) -> String {
        match &self.provider {
            Provider::Bundled => "the iris.toml bundled with Iris".to_string(),
            Provider::Package { manifest, .. } => manifest.display().to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ForeignUnit<'c> {
    pub module: &'c str,
    pub build: &'c ForeignBuild,
    pub header: String,
}

#[derive(Debug, Clone)]
pub struct ForeignConfiguration {
    platform: Platform,
    entries: BTreeMap<SmolStr, ForeignEntry>,
}

#[derive(Debug, Error)]
pub enum ConfigurationError {
    #[error("{path}: {message}", path = path.display())]
    Parse { path: PathBuf, message: String },
    #[error(
        "{path}: package `{package}` configures foreign code for `{module}`, which it does not define; only the package that defines a module can provide its foreign code",
        path = path.display()
    )]
    UndefinedModule { path: PathBuf, package: SmolStr, module: SmolStr },
    #[error("packages `{first}` and `{second}` both provide foreign code for `{module}`")]
    DuplicateProvider { module: SmolStr, first: SmolStr, second: SmolStr },
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    #[serde(default)]
    foreign: BTreeMap<String, ManifestEntry>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct ManifestEntry {
    #[serde(default)]
    sources: Vec<String>,
    #[serde(default)]
    pkg_config: Vec<String>,
    #[serde(default)]
    compile: Vec<String>,
    #[serde(default)]
    link: Vec<String>,
    #[serde(default)]
    consumes: BTreeMap<String, Vec<u32>>,
    #[serde(default)]
    linux: ManifestBuild,
    #[serde(default)]
    macos: ManifestBuild,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct ManifestBuild {
    #[serde(default)]
    sources: Vec<String>,
    #[serde(default)]
    pkg_config: Vec<String>,
    #[serde(default)]
    compile: Vec<String>,
    #[serde(default)]
    link: Vec<String>,
}

fn parse_manifest(path: &Path, contents: &str) -> Result<Manifest, ConfigurationError> {
    toml::from_str(contents).map_err(|error| ConfigurationError::Parse {
        path: path.to_path_buf(),
        message: error.to_string(),
    })
}

impl ManifestEntry {
    fn into_entry<F>(self, platform: Platform, provider: Provider, mut source: F) -> ForeignEntry
    where
        F: FnMut(String) -> ForeignSource,
    {
        let specific = match platform {
            Platform::Linux => self.linux,
            Platform::Macos => self.macos,
        };

        let sources = self.sources.into_iter().chain(specific.sources);
        let build = ForeignBuild {
            sources: sources.map(&mut source).collect(),
            pkg_config: self.pkg_config.into_iter().chain(specific.pkg_config).collect(),
            compile: self.compile.into_iter().chain(specific.compile).collect(),
            link: self.link.into_iter().chain(specific.link).collect(),
        };

        let consumes = self.consumes.into_iter();
        let consumes = consumes.map(|(name, positions)| (SmolStr::new(name), positions));
        ForeignEntry { provider, build, consumes: consumes.collect() }
    }
}

impl ForeignConfiguration {
    pub fn bundled(platform: Platform) -> ForeignConfiguration {
        let manifest = parse_manifest(Path::new("iris.toml"), BUNDLED_MANIFEST)
            .expect("invariant violated: the bundled iris.toml is malformed");

        let mut entries = BTreeMap::new();
        for (module, entry) in manifest.foreign {
            let entry = entry.into_entry(platform, Provider::Bundled, |name| {
                let source = BUNDLED_SOURCES.iter().find(|&&(bundled, _)| bundled == name);
                let &(name, contents) = source
                    .expect("invariant violated: the bundled iris.toml names a missing source");
                ForeignSource::Bundled { name, contents }
            });
            entries.insert(SmolStr::new(module), entry);
        }

        ForeignConfiguration { platform, entries }
    }

    pub fn add_package<F>(
        &mut self,
        package: &str,
        root: &Path,
        contents: &str,
        defines: F,
    ) -> Result<(), ConfigurationError>
    where
        F: Fn(&str) -> bool,
    {
        let path = root.join("iris.toml");
        let manifest = parse_manifest(&path, contents)?;

        for (module, entry) in manifest.foreign {
            if !defines(&module) {
                return Err(ConfigurationError::UndefinedModule {
                    path,
                    package: SmolStr::new(package),
                    module: SmolStr::new(module),
                });
            }

            let module = SmolStr::new(module);
            if let Some(existing) = self.entries.get(&module)
                && let Provider::Package { name: first, .. } = &existing.provider
            {
                return Err(ConfigurationError::DuplicateProvider {
                    module,
                    first: first.clone(),
                    second: SmolStr::new(package),
                });
            }

            let name = SmolStr::new(package);
            let provider = Provider::Package { name, manifest: path.clone() };
            let entry = entry.into_entry(self.platform, provider, |source| {
                ForeignSource::File(root.join(source))
            });
            self.entries.insert(module, entry);
        }

        Ok(())
    }

    pub fn entry(&self, module: &str) -> Option<&ForeignEntry> {
        self.entries.get(module)
    }

    pub fn unit<'c>(&'c self, module: &'c Module) -> Option<ForeignUnit<'c>> {
        let entry = self.entries.get(&module.name)?;
        let header = foreign_header(module, entry);
        Some(ForeignUnit { module: &module.name, build: &entry.build, header })
    }
}
