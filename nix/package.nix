{
  lib,
  rustPlatform,
  versionCheckHook,
}:
let
  cliManifest = lib.importTOML ../compiler-executable/iris-cli/Cargo.toml;
in
rustPlatform.buildRustPackage {
  pname = "purescript-iris";
  version = cliManifest.package.version;
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../compiler-backend
      ../compiler-core
      ../compiler-executable
      ../compiler-frontend
      ../compiler-services
      ../tests-compatibility
      ../tests-e2e
      ../tests-support
      (lib.fileset.difference ../tests-integration ../tests-integration/fixtures)
    ];
  };
  cargoLock.lockFile = ../Cargo.lock;
  buildType = "dist";
  cargoBuildFlags = [
    "--package"
    "iris-cli"
  ];
  cargoTestFlags = [
    "--package"
    "iris-cli"
    "--lib"
  ];
  env.IRIS_PACKAGE_MANAGER = "Nix";
  nativeInstallCheckInputs = [ versionCheckHook ];
  doInstallCheck = true;
  postInstallCheck = ''
    if "$out/bin/iris" self update 2> self-update.log; then
      echo "expected iris self update to fail in a Nix build" >&2
      exit 1
    fi
    grep -Fx "this Iris was packaged by Nix; update it with Nix" self-update.log
  '';
  meta = {
    description = "PureScript compiler";
    homepage = cliManifest.package.homepage;
    license = lib.licenses.bsd3;
    mainProgram = "iris";
    platforms = import ./systems.nix;
  };
}
