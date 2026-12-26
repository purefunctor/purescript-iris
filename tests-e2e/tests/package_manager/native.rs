use std::process::Command;

use super::support::{TestWorkspace, assert_success};

fn native_workspace(main: &str, foreign: &str, manifest: &str) -> TestWorkspace {
    let workspace = TestWorkspace::empty();
    workspace.write(
        "spago.yaml",
        r#"workspace: {}
package:
  name: application
  dependencies: []
"#,
    );
    workspace.write(
        "src/Effect.purs",
        r#"module Effect where

foreign import data Effect :: Type -> Type
"#,
    );
    workspace.write("src/Main.purs", main);
    workspace.write("src/Main.c", foreign);
    workspace.write("iris.toml", manifest);
    workspace
}

const GREETING: &str = r#"module Main where

import Effect (Effect)

foreign import data Unit :: Type

foreign import greet :: Int -> Effect Unit

main :: Effect Unit
main = greet 3
"#;

const GREETING_C: &str = r#"#include "iris.h"

#include <stdio.h>

iris_value Main__greet(int32_t count) {
  printf("hello from C, %d times\n", count);
  return IRIS_UNIT;
}
"#;

const MANIFEST: &str = r#"[foreign."Main"]
sources = ["src/Main.c"]
"#;

#[test]
fn runs_a_native_executable_with_c_foreign_code() {
    let workspace = native_workspace(GREETING, GREETING_C, MANIFEST);

    let output = workspace.command(&["run", "--backend", "native", "--quiet"]);

    insta::assert_snapshot!(workspace.report(&output), @"
    status: 0
    --- stdout
    hello from C, 3 times
    --- stderr
    ");
}

#[test]
fn builds_a_native_executable_into_the_output_directory() {
    let workspace = native_workspace(GREETING, GREETING_C, MANIFEST);

    let output = workspace.command(&["build", "--backend", "native", "--quiet"]);
    assert_success(&output);

    let executable = Command::new(workspace.path().join("output/native/Main")).output().unwrap();
    insta::assert_snapshot!(workspace.report(&executable), @"
    status: 0
    --- stdout
    hello from C, 3 times
    --- stderr
    ");
}

#[test]
fn emits_native_inputs_without_resolving_the_toolchain() {
    let manifest = format!("{MANIFEST}pkg-config = [\"iris-missing-library\"]\n");
    let workspace = native_workspace(GREETING, GREETING_C, &manifest);
    let output = workspace
        .command_builder("", &["build", "--backend", "native", "--emit-only", "--quiet"])
        .env("IRIS_CLANG", workspace.path().join("missing-clang"))
        .output()
        .unwrap();
    assert_success(&output);

    let directory = workspace.path().join("output/native/Main.build");
    let plan = workspace.read("output/native/Main.build/build.json");
    let plan: serde_json::Value = serde_json::from_str(&plan).unwrap();
    let unit = &plan["foreign"][0];
    assert_eq!(unit["package"], "application");
    assert_eq!(unit["pkg_config"][0], "iris-missing-library");
    assert_eq!(std::fs::read_to_string(unit["sources"][0].as_str().unwrap()).unwrap(), GREETING_C);
    for file in ["program.ll", "runtime.c", "iris.h", unit["header"].as_str().unwrap()] {
        assert!(directory.join(file).is_file(), "missing {file}");
    }
    assert!(!workspace.path().join("output/native/Main").exists());
}

#[test]
fn rebuilds_foreign_code_when_an_included_header_changes() {
    let foreign = GREETING_C.replace("count);", "count * SCALE);");
    let foreign =
        foreign.replace("#include <stdio.h>", "#include <stdio.h>\n\n#include \"scale.h\"");
    let workspace = native_workspace(GREETING, &foreign, MANIFEST);
    workspace.write("src/scale.h", "#define SCALE 2\n");

    let first = workspace.command(&["run", "--backend", "native", "--quiet"]);
    workspace.write("src/scale.h", "#define SCALE 7\n");
    let second = workspace.command(&["run", "--backend", "native", "--quiet"]);

    insta::assert_snapshot!(workspace.report(&first), @"
    status: 0
    --- stdout
    hello from C, 6 times
    --- stderr
    ");
    insta::assert_snapshot!(workspace.report(&second), @"
    status: 0
    --- stdout
    hello from C, 21 times
    --- stderr
    ");
}

#[test]
fn reports_the_exit_status_of_a_native_program() {
    let foreign = r#"#include "iris.h"

#include <stdlib.h>

iris_value Main__greet(int32_t count) { exit(count); }
"#;
    let workspace = native_workspace(GREETING, foreign, MANIFEST);

    let output = workspace.command(&["run", "--backend", "native", "--quiet"]);

    insta::assert_snapshot!(workspace.report(&output), @"
    status: 3
    --- stdout
    --- stderr
    [WORKSPACE]/output/native/Main exited with exit code: 3
    ");
}

#[test]
fn reports_invalid_consuming_slots_in_iris_toml() {
    let manifest = r#"[foreign."Main"]
sources = ["src/Main.c"]

[foreign."Main".consumes]
greet = [1]
"#;
    let workspace = native_workspace(GREETING, GREETING_C, manifest);

    let output = workspace.command(&["run", "--backend", "native", "--quiet"]);

    insta::assert_snapshot!(workspace.report(&output), @"
    status: 1
    --- stdout
    --- stderr
    [WORKSPACE]/iris.toml: `consumes` for `Main.greet` lists argument 1, which is an unboxed Int and has no reference count to consume
    ");
}

#[test]
fn rejects_foreign_code_that_disagrees_with_its_declared_type() {
    let foreign = GREETING_C.replace("int32_t count", "int64_t count").replace("%d", "%ld");
    let workspace = native_workspace(GREETING, &foreign, MANIFEST);

    let output = workspace.command(&["build", "--backend", "native", "--quiet"]);

    let report = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{report}");
    assert!(report.contains("compiling the foreign code of `Main` failed"), "{report}");
    assert!(report.contains("conflicting types for 'Main__greet'"), "{report}");
    assert!(report.contains("iris/Main.h"), "{report}");
}

#[test]
fn rejects_foreign_code_with_internal_linkage() {
    let foreign = GREETING_C.replace("iris_value Main__greet", "static iris_value Main__greet");
    let workspace = native_workspace(GREETING, &foreign, MANIFEST);

    let output = workspace.command(&["build", "--backend", "native", "--quiet"]);

    let report = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{report}");
    assert!(report.contains("static declaration of 'Main__greet'"), "{report}");
}

#[test]
fn tests_with_a_native_executable() {
    let workspace = native_workspace(GREETING, GREETING_C, MANIFEST);
    workspace.write(
        "spago.yaml",
        r#"workspace: {}
package:
  name: application
  dependencies: []
  test:
    main: Test.Main
    dependencies: []
"#,
    );
    workspace.write(
        "test/Test/Main.purs",
        r#"module Test.Main where

import Effect (Effect)
import Main (Unit, greet)

main :: Effect Unit
main = greet 5
"#,
    );

    let output = workspace.command(&["test", "--backend", "native", "--quiet"]);

    insta::assert_snapshot!(workspace.report(&output), @"
    status: 0
    --- stdout
    hello from C, 5 times
    --- stderr
    ");
}
