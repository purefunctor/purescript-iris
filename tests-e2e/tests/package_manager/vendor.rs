use super::support::{TestWorkspace, assert_success};

#[test]
fn vendors_an_editable_package_before_adding_it_as_a_dependency() {
    let workspace = TestWorkspace::empty();
    let manifest = "package:\n  name: app\n  dependencies: []\nworkspace:\n  packageSet:\n    registry: 82.1.1\n";
    workspace.write("spago.yaml", manifest);
    workspace.write("src/Main.purs", "module Main where\n");

    assert_success(&workspace.command_in("src", &["vendor", "iris-effect"]));
    assert_eq!(workspace.read("spago.yaml"), manifest);
    assert!(!workspace.path().join("spago.lock").exists());
    assert!(workspace.spago_calls().is_empty());

    let path = "lib/iris-effect/src/Iris/Effect/Eff.purs";
    let edited = workspace.read(path).replace("mapError", "customMapError");
    workspace.write(path, &edited);

    let rejected = workspace.command(&["vendor", "iris-effect", "--dir", "."]);
    assert!(!rejected.status.success());
    assert_eq!(workspace.read(path), edited);
    assert!(!workspace.path().join("iris-effect").exists());

    assert_success(&workspace.command(&["add", "iris-effect"]));
    workspace.write(
        "src/Main.purs",
        "module Main where\nimport Iris.Effect.Eff as Eff\nimport Iris.Effect.Time as Time\ntransform = Eff.customMapError\ndeadline = Time.timeout\n",
    );
    assert_success(&workspace.command(&["build", "--quiet"]));
    assert!(workspace.module_metadata("Iris.Effect.Eff").is_some());
    assert!(workspace.path().join("output/Iris.Effect.Fiber/foreign.js").is_file());
    assert!(workspace.path().join("output/Iris.Effect.Time/foreign.js").is_file());
}

#[test]
fn vendors_beside_other_workspace_members_without_changing_them() {
    for directory in [".", "packages"] {
        let workspace = TestWorkspace::empty();
        let root = "workspace: {}\n";
        let app = "package:\n  name: app\n  dependencies: []\n";
        workspace.write("spago.yaml", root);
        workspace.write("packages/app/spago.yaml", app);
        workspace.write("spago.lock", "{}\n");

        let output =
            workspace.command_in("packages/app", &["vendor", "iris-effect", "--dir", directory]);
        assert_success(&output);
        let package = workspace.path().join(directory).join("iris-effect");
        assert!(package.join("spago.yaml").is_file());
        assert!(package.join("LICENSE").is_file());
        assert_eq!(workspace.read("spago.yaml"), root);
        assert_eq!(workspace.read("packages/app/spago.yaml"), app);
        assert_eq!(workspace.read("spago.lock"), "{}\n");
    }
}

#[test]
fn refuses_to_overwrite_an_existing_directory() {
    let workspace = TestWorkspace::empty();
    workspace.write("spago.yaml", "workspace: {}\n");
    workspace.write("lib/iris-effect/LICENSE", "original");

    let output = workspace.command(&["vendor", "iris-effect"]);
    assert!(!output.status.success());
    assert_eq!(workspace.read("lib/iris-effect/LICENSE"), "original");
    assert!(!workspace.path().join("lib/iris-effect/spago.yaml").exists());
}
