use std::fs;
use std::path::{Path, PathBuf};

use iris_build::{
    DiscoveredPackage, DiscoveredPackages, PackagesError, Workspace, discover_packages,
};

fn write_file(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("test file must have a parent")).unwrap();
    fs::write(path, contents).unwrap();
}

fn write_registry(root: &Path, name: &str, version: &str, module: &str) {
    let directory = root.join(format!(".spago/p/{name}-{version}"));
    write_file(
        &directory.join(format!("src/{module}")),
        r#"module Test where
"#,
    );
}

fn workspace(root: &Path, selected: Option<&str>) -> Workspace {
    Workspace::discover(root, selected, None).unwrap()
}

fn package<'a>(discovered: &'a DiscoveredPackages, name: &str) -> &'a DiscoveredPackage {
    discovered.packages.iter().find(|package| package.name == name).unwrap()
}

/// Discovered files are under the canonical workspace root, which differs from a temporary
/// directory reached through a symlink, as on macOS.
fn relative_files(root: &Path, package: &DiscoveredPackage) -> Vec<String> {
    let root = dunce::canonicalize(root).unwrap();
    let mut files = package
        .files
        .iter()
        .map(|path| path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"))
        .collect::<Vec<_>>();
    files.sort();
    files
}

#[test]
fn skips_packages_inside_the_output_directory() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let manifest = "package:\n  name: application\n  dependencies: []\nworkspace: {}\n";
    write_file(&root.join("spago.yaml"), manifest);
    let generated = "package:\n  name: generated\n  dependencies: []\n";
    write_file(&root.join("output/generated/spago.yaml"), generated);
    write_file(&root.join("build/generated/spago.yaml"), generated);

    let default = Workspace::discover(root, None, None).unwrap();
    let elsewhere = dunce::canonicalize(root).unwrap().join("build");
    let configured = Workspace::discover(root, None, Some(&elsewhere)).unwrap();

    assert!(matches!(
        Workspace::discover(root, None, Some(Path::new("/nonexistent"))),
        Err(iris_build::WorkspaceError::DuplicatePackage { .. })
    ));
    assert_eq!(default.packages.keys().collect::<Vec<_>>(), ["application", "generated"]);
    assert_eq!(configured.packages.keys().collect::<Vec<_>>(), ["application", "generated"]);
    assert!(default.packages["generated"].root.ends_with("build/generated"));
    assert!(configured.packages["generated"].root.ends_with("output/generated"));
}

#[test]
fn discovers_exact_registry_closure_from_lockfile() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [foo]
workspace: {}
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_file(
        &root.join("test/Test.Main.purs"),
        r#"module Test.Main where
"#,
    );
    write_registry(root, "foo", "1.0.0", "Foo.purs");
    write_registry(root, "foo", "2.0.0", "Foo.purs");
    write_registry(root, "foo-bar", "9.0.0", "FooBar.purs");
    write_registry(root, "bar", "1.2.3", "Bar.purs");
    write_file(
        &root.join("spago.lock"),
        r#"{
  "packages": {
    "foo": {"type": "registry", "version": "1.0.0", "dependencies": ["bar"]},
    "bar": {"type": "registry", "version": "1.2.3", "dependencies": []},
    "unfetched": {"type": "registry", "version": "3.0.0", "dependencies": []}
  }
}"#,
    );

    let discovered = discover_packages(&workspace(root, None)).unwrap();
    let names = discovered.packages.iter().map(|package| package.name.as_str()).collect::<Vec<_>>();
    assert_eq!(names, ["application", "bar", "foo"]);
    assert_eq!(
        relative_files(root, package(&discovered, "application")),
        ["src/Main.purs", "test/Test.Main.purs"]
    );
    assert_eq!(
        relative_files(root, package(&discovered, "foo")),
        [".spago/p/foo-1.0.0/src/Foo.purs"]
    );
    assert_eq!(package(&discovered, "foo").roots, [PathBuf::from(".spago/p/foo-1.0.0")]);
    assert_eq!(package(&discovered, "foo").dependencies, ["bar"]);
}

#[cfg(unix)]
#[test]
fn assigns_symlinked_sources_by_their_discovery_location() {
    use std::os::unix::fs::symlink;

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let common = tempfile::tempdir().unwrap();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: []
workspace: {}
"#,
    );
    write_file(
        &common.path().join("Common.purs"),
        r#"module Common where
"#,
    );
    fs::create_dir(root.join("src")).unwrap();
    symlink(common.path().join("Common.purs"), root.join("src/Common.purs")).unwrap();

    let discovered = discover_packages(&workspace(root, None)).unwrap();

    assert_eq!(relative_files(root, package(&discovered, "application")), ["src/Common.purs"]);
}

#[test]
fn ignores_workspace_test_dependencies_without_a_test_directory() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: []
  test:
    main: Test.Main
    dependencies: [spec]
workspace: {}
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );

    let discovered = discover_packages(&workspace(root, None)).unwrap();

    assert!(package(&discovered, "application").dependencies.is_empty());
    assert!(discovered.packages.iter().all(|package| package.name != "spec"));
}

#[test]
fn ignores_tests_of_transitive_workspace_packages() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [library]
workspace: {}
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_file(
        &root.join("library/spago.yaml"),
        r#"package:
  name: library
  dependencies: []
  test:
    main: Test.Main
    dependencies: [spec]
"#,
    );
    write_file(
        &root.join("library/src/Library.purs"),
        r#"module Library where
"#,
    );
    write_file(
        &root.join("library/test/Test.Main.purs"),
        r#"module Test.Main where
"#,
    );

    let discovered = discover_packages(&workspace(root, Some("application"))).unwrap();

    assert_eq!(relative_files(root, package(&discovered, "library")), ["library/src/Library.purs"]);
    assert!(package(&discovered, "library").dependencies.is_empty());
    assert!(discovered.packages.iter().all(|package| package.name != "spec"));
}

#[test]
fn discovers_inline_git_and_local_dependencies() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [fakelib, locallib]
workspace: {}
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_file(
        &root.join(".spago/p/fakelib/feature_-_name%stest%cone/src/Fakelib.purs"),
        r#"module Fakelib where
"#,
    );
    write_registry(root, "prelude", "6.0.0", "Prelude.purs");
    write_file(
        &root.join("vendor/locallib/src/Locallib.purs"),
        r#"module Locallib where
"#,
    );
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{
  "fakelib":{"type":"git","rev":"feature_Name/test:one","dependencies":["prelude"]},
  "locallib":{"type":"local","path":"vendor/locallib","dependencies":[]},
  "prelude":{"type":"registry","version":"6.0.0","dependencies":[]}
}}"#,
    );

    let discovered = discover_packages(&workspace(root, None)).unwrap();
    assert_eq!(
        relative_files(root, package(&discovered, "fakelib")),
        [".spago/p/fakelib/feature_-_name%stest%cone/src/Fakelib.purs"]
    );
    assert_eq!(package(&discovered, "fakelib").dependencies[0], "prelude");
    assert!(package(&discovered, "locallib").editable);
}

#[test]
fn local_extra_packages_use_locked_dependencies() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [locallib]
workspace:
  extraPackages:
    locallib:
      path: vendor/locallib
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_file(
        &root.join("vendor/lockedlib/src/Locallib.purs"),
        r#"module Locallib where
"#,
    );
    write_registry(root, "prelude", "6.0.0", "Prelude.purs");
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{
  "locallib":{"type":"local","path":"vendor/lockedlib","dependencies":["prelude"]},
  "prelude":{"type":"registry","version":"6.0.0","dependencies":[]}
}}"#,
    );

    let discovered = discover_packages(&workspace(root, None)).unwrap();

    assert_eq!(package(&discovered, "locallib").dependencies, ["prelude"]);
    assert_eq!(
        relative_files(root, package(&discovered, "locallib")),
        ["vendor/lockedlib/src/Locallib.purs"]
    );
    assert!(package(&discovered, "locallib").editable);
    assert!(discovered.packages.iter().any(|package| package.name == "prelude"));
}

#[test]
fn explicit_empty_git_dependencies_override_the_checkout_manifest() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [fakelib]
workspace:
  extraPackages:
    fakelib:
      git: https://example.com/fakelib.git
      ref: abc123
      dependencies: []
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_file(
        &root.join(".spago/p/fakelib/abc123/spago.yaml"),
        r#"package:
  name: fakelib
  dependencies: [prelude]
"#,
    );
    write_file(
        &root.join(".spago/p/fakelib/abc123/src/Fakelib.purs"),
        r#"module Fakelib where
"#,
    );
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{"fakelib":{"type":"git","rev":"abc123","dependencies":[]}}}"#,
    );

    let discovered = discover_packages(&workspace(root, None)).unwrap();

    assert!(package(&discovered, "fakelib").dependencies.is_empty());
    assert!(discovered.packages.iter().all(|package| package.name != "prelude"));
}

#[test]
fn reads_only_library_dependencies_from_resolved_git_checkout_subdirectory() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [fakelib]
workspace:
  extraPackages:
    fakelib:
      git: https://example.com/fakelib.git
      ref: V1.0.0
      subdir: packages/fakelib
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_file(
        &root.join(".spago/p/fakelib/deadbee/packages/fakelib/spago.yaml"),
        r#"package:
  name: fakelib
  dependencies: [prelude]
  test:
    main: Test.Main
    dependencies: [spec]
"#,
    );
    write_file(
        &root.join(".spago/p/fakelib/deadbee/packages/fakelib/src/Fakelib.purs"),
        r#"module Fakelib where
"#,
    );
    write_file(
        &root.join(".spago/p/fakelib/_v1.0.0/packages/fakelib/src/Stale.purs"),
        r#"module Stale where
"#,
    );
    write_registry(root, "prelude", "6.0.0", "Prelude.purs");
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{
  "fakelib":{"type":"git","rev":"deadbee","subdir":"packages/fakelib","dependencies":["prelude"]},
  "prelude":{"type":"registry","version":"6.0.0","dependencies":[]}
}}"#,
    );

    let discovered = discover_packages(&workspace(root, None)).unwrap();
    assert_eq!(package(&discovered, "fakelib").dependencies, ["prelude"]);
    assert!(discovered.packages.iter().all(|package| package.name != "spec"));
    assert_eq!(
        relative_files(root, package(&discovered, "fakelib")),
        [".spago/p/fakelib/deadbee/packages/fakelib/src/Fakelib.purs"]
    );
}

#[test]
fn escapes_git_refs_with_spago_unicode_semantics() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [decimal-ref, derived-case-ref, fallback-case-ref, future-case-ref, uppercase-ref]
workspace: {}
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_file(
        &root.join(".spago/p/decimal-ref/release%b2/src/Decimal.purs"),
        r#"module Decimal where
"#,
    );
    write_file(
        &root.join(".spago/p/derived-case-ref/%2b0%2160/src/DerivedCase.purs"),
        r#"module DerivedCase where
"#,
    );
    write_file(
        &root.join(".spago/p/fallback-case-ref/_ϒ/src/FallbackCase.purs"),
        r#"module FallbackCase where
"#,
    );
    write_file(
        &root.join(".spago/p/future-case-ref/%10570/src/FutureCase.purs"),
        r#"module FutureCase where
"#,
    );
    write_file(
        &root.join(".spago/p/uppercase-ref/_i/src/Uppercase.purs"),
        r#"module Uppercase where
"#,
    );
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{
  "decimal-ref":{"type":"git","rev":"release²","dependencies":[]},
  "derived-case-ref":{"type":"git","rev":"ʰⅠ","dependencies":[]},
  "fallback-case-ref":{"type":"git","rev":"ϒ","dependencies":[]},
  "future-case-ref":{"type":"git","rev":"𐕰","dependencies":[]},
  "uppercase-ref":{"type":"git","rev":"İ","dependencies":[]}
}}"#,
    );

    let discovered = discover_packages(&workspace(root, None)).unwrap();

    assert_eq!(
        relative_files(root, package(&discovered, "decimal-ref")),
        [".spago/p/decimal-ref/release%b2/src/Decimal.purs"]
    );
    assert_eq!(
        relative_files(root, package(&discovered, "derived-case-ref")),
        [".spago/p/derived-case-ref/%2b0%2160/src/DerivedCase.purs"]
    );
    assert_eq!(
        relative_files(root, package(&discovered, "fallback-case-ref")),
        [".spago/p/fallback-case-ref/_ϒ/src/FallbackCase.purs"]
    );
    assert_eq!(
        relative_files(root, package(&discovered, "future-case-ref")),
        [".spago/p/future-case-ref/%10570/src/FutureCase.purs"]
    );
    assert_eq!(
        relative_files(root, package(&discovered, "uppercase-ref")),
        [".spago/p/uppercase-ref/_i/src/Uppercase.purs"]
    );
}

fn git_subdirectory_error(subdir: &str) -> PackagesError {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [fakelib]
workspace: {}
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_file(
        &root.join(".spago/p/fakelib/abc123/src/Fakelib.purs"),
        r#"module Fakelib where
"#,
    );
    write_file(
        &root.join("spago.lock"),
        &format!(
            r#"{{"packages":{{"fakelib":{{"type":"git","rev":"abc123","subdir":"{subdir}","dependencies":[]}}}}}}"#
        ),
    );
    discover_packages(&workspace(root, None)).unwrap_err()
}

#[test]
fn rejects_unsafe_git_subdirectories() {
    for subdir in ["/tmp/fakelib", "../fakelib", "./fakelib"] {
        assert!(matches!(
            git_subdirectory_error(subdir),
            PackagesError::UnsafeGitSubdirectory { .. }
        ));
    }
}

#[cfg(unix)]
#[test]
fn rejects_git_subdirectory_symlink_escape() {
    use std::os::unix::fs::symlink;

    let directory = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [fakelib]
workspace: {}
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    fs::create_dir_all(root.join(".spago/p/fakelib/abc123")).unwrap();
    symlink(outside.path(), root.join(".spago/p/fakelib/abc123/package")).unwrap();
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{"fakelib":{"type":"git","rev":"abc123","subdir":"package","dependencies":[]}}}"#,
    );
    let error = discover_packages(&workspace(root, None)).unwrap_err();
    assert!(matches!(error, PackagesError::EscapedGitSubdirectory { .. }));
}

#[test]
fn discovers_legacy_git_packages() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [legacy]
workspace:
  extraPackages:
    legacy:
      repo: https://example.com/legacy.git
      version: V1.0.0
      dependencies: [prelude]
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_file(
        &root.join(".spago/p/legacy/deadbee/src/Legacy.purs"),
        r#"module Legacy where
"#,
    );
    write_registry(root, "prelude", "6.0.0", "Prelude.purs");
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{
  "legacy":{"type":"git","rev":"deadbee","dependencies":["prelude"]},
  "prelude":{"type":"registry","version":"6.0.0","dependencies":[]}
}}"#,
    );

    let discovered = discover_packages(&workspace(root, None)).unwrap();

    assert_eq!(package(&discovered, "legacy").dependencies, ["prelude"]);
    assert_eq!(
        relative_files(root, package(&discovered, "legacy")),
        [".spago/p/legacy/deadbee/src/Legacy.purs"]
    );
}

#[test]
fn reports_unfetched_and_conflicting_packages() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [missing]
workspace: {}
"#,
    );
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{"missing":{"type":"registry","version":"1.0.0","dependencies":[]}}}"#,
    );
    assert!(matches!(
        discover_packages(&workspace(root, None)).unwrap_err(),
        PackagesError::UnfetchedPackage { .. }
    ));

    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [selfish]
workspace: {}
"#,
    );
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{"selfish":{"type":"local","path":".","dependencies":[]}}}"#,
    );
    assert!(matches!(
        discover_packages(&workspace(root, None)).unwrap_err(),
        PackagesError::ConflictingSource { .. }
    ));
}

#[test]
fn requires_locked_package_dependencies() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: [foo]
workspace: {}
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_registry(root, "foo", "1.0.0", "Foo.purs");
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{"foo":{"type":"registry","version":"1.0.0"}}}"#,
    );
    assert!(matches!(
        discover_packages(&workspace(root, None)).unwrap_err(),
        PackagesError::ParseResolution { .. }
    ));
}

#[test]
fn resolves_git_packages_from_the_lock_without_extra_package_declarations() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        "package:\n  name: application\n  dependencies: [gitlib]\nworkspace: {}\n",
    );
    write_file(&root.join("src/Main.purs"), "module Main where\n");
    write_file(&root.join(".spago/p/gitlib/deadbee/src/Gitlib.purs"), "module Gitlib where\n");
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{"gitlib":{"type":"git","rev":"deadbee","dependencies":[]}}}"#,
    );

    let discovered = discover_packages(&workspace(root, None)).unwrap();
    assert_eq!(
        relative_files(root, package(&discovered, "gitlib")),
        [".spago/p/gitlib/deadbee/src/Gitlib.purs"]
    );
}

#[test]
fn reports_missing_locked_dependencies_and_local_roots() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        "package:\n  name: application\n  dependencies: [locallib]\nworkspace: {}\n",
    );
    write_file(&root.join("src/Main.purs"), "module Main where\n");
    write_file(
        &root.join("spago.lock"),
        r#"{"packages":{"locallib":{"type":"local","path":"vendor/locallib","dependencies":["missing"]}}}"#,
    );
    assert!(matches!(
        discover_packages(&workspace(root, None)).unwrap_err(),
        PackagesError::MissingLocalPackage { .. }
    ));

    write_file(&root.join("vendor/locallib/src/Locallib.purs"), "module Locallib where\n");
    assert!(matches!(
        discover_packages(&workspace(root, None)).unwrap_err(),
        PackagesError::MissingPackageResolution { name } if name == "missing"
    ));
}

#[test]
fn limits_closure_to_selected_workspace_package() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write_file(
        &root.join("spago.yaml"),
        r#"package:
  name: application
  dependencies: []
workspace: {}
"#,
    );
    write_file(
        &root.join("src/Main.purs"),
        r#"module Main where
"#,
    );
    write_file(
        &root.join("other/spago.yaml"),
        r#"package:
  name: other
  dependencies: []
"#,
    );
    write_file(
        &root.join("other/src/Other.purs"),
        r#"module Other where
"#,
    );

    let selected = discover_packages(&workspace(root, Some("other"))).unwrap();
    assert_eq!(
        selected.packages.iter().map(|package| package.name.as_str()).collect::<Vec<_>>(),
        ["other"]
    );
    let all = discover_packages(&workspace(root, None)).unwrap();
    assert_eq!(
        all.packages.iter().map(|package| package.name.as_str()).collect::<Vec<_>>(),
        ["application", "other"]
    );
}
