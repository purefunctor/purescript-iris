{
  nixConfig = {
    extra-substituters = [ "https://purescript-iris.cachix.org" ];
    extra-trusted-public-keys = [
      "purescript-iris.cachix.org-1:ncKYJ/ktZcmgsvkCjlnNBZgMH5oivq1t5yEbtSZXt+U="
    ];
  };

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      lib = nixpkgs.lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forEachSystem =
        function:
        lib.genAttrs systems (
          system:
          function (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );
      stableRust = pkgs: pkgs.rust-bin.stable."1.100.0".minimal;
      cliManifest = lib.importTOML ./compiler-executable/iris-cli/Cargo.toml;
    in
    {
      packages = forEachSystem (
        pkgs:
        let
          rustPlatform = pkgs.makeRustPlatform {
            cargo = stableRust pkgs;
            rustc = stableRust pkgs;
          };
          iris = rustPlatform.buildRustPackage {
            pname = "iris";
            version = cliManifest.package.version;
            src = lib.fileset.toSource {
              root = ./.;
              fileset = lib.fileset.unions [
                ./Cargo.toml
                ./Cargo.lock
                ./compiler-backend
                ./compiler-core
                ./compiler-executable
                ./compiler-frontend
                ./compiler-services
                ./tests-compatibility
                ./tests-e2e
                ./tests-support
                (lib.fileset.difference ./tests-integration ./tests-integration/fixtures)
              ];
            };
            cargoLock.lockFile = ./Cargo.lock;
            buildType = "dist";
            cargoBuildFlags = [
              "--package"
              "iris-cli"
            ];
            env.IRIS_PACKAGE_MANAGER = "Nix";
            doCheck = false;
            nativeInstallCheckInputs = [ pkgs.versionCheckHook ];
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
              platforms = systems;
            };
          };
        in
        {
          inherit iris;
          default = iris;
        }
      );

      formatter = forEachSystem (pkgs: pkgs.nixfmt-tree);

      devShells = forEachSystem (
        pkgs:
        let
          rust = (stableRust pkgs).override {
            extensions = [
              "clippy"
              "rustfmt"
            ];
            targets = [ "wasm32-unknown-unknown" ];
          };
          nightlyRust = pkgs.rust-bin.nightly."2026-11-16".minimal.override {
            extensions = [ "rustfmt" ];
          };
        in
        {
          default = pkgs.mkShell {
            packages = [
              rust
              pkgs.nodejs_22
              pkgs.pnpm_12
              pkgs.just
              pkgs.cargo-insta
              pkgs.cargo-nextest
              pkgs.cargo-edit
              pkgs.cargo-bundle-licenses
              pkgs.pkg-config
              pkgs.openssl
            ];
            IRIS_NIGHTLY_RUSTFMT = "${nightlyRust}/bin/rustfmt";
            shellHook = ''
              repository_root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
              export PNPM_CONFIG_STORE_DIR="$repository_root/target/pnpm-store"
              export PNPM_CONFIG_CACHE_DIR="$repository_root/target/pnpm-cache"
              unset repository_root
            '';
          };

          verification = pkgs.mkShellNoCC {
            packages = [ pkgs.temurin-bin-25 ];
          };
        }
      );
    };
}
