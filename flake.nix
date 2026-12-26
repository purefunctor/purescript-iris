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
    {
      self,
      nixpkgs,
      rust-overlay,
      ...
    }:
    let
      lib = nixpkgs.lib;
      systems = import ./nix/systems.nix;
      forEachSystem = function: lib.genAttrs systems (system: function nixpkgs.legacyPackages.${system});
    in
    {
      lib = forEachSystem (
        pkgs:
        import ./nix/native.nix {
          inherit pkgs;
          iris = self.packages.${pkgs.stdenv.hostPlatform.system}.purescript-iris;
        }
      );

      packages = forEachSystem (
        pkgs:
        let
          purescript-iris = pkgs.callPackage ./nix/package.nix { };
        in
        {
          inherit purescript-iris;
          default = purescript-iris;
        }
        // lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
          purescript-iris-musl = pkgs.pkgsStatic.callPackage ./nix/package.nix { };
        }
      );

      formatter = forEachSystem (pkgs: pkgs.nixfmt-tree);

      devShells = forEachSystem (
        pkgs:
        let
          rustBin = rust-overlay.lib.mkRustBin { } pkgs;
          rust = rustBin.fromRustupToolchainFile ./rust-toolchain.toml;
          nightlyRust = rustBin.nightly."2026-11-16".minimal.override {
            extensions = [ "rustfmt" ];
          };
        in
        {
          default = pkgs.mkShell {
            packages = [
              rust
              pkgs.llvmPackages.clang
              pkgs.llvmPackages.lld
              pkgs.nodejs_22
              pkgs.pnpm_12
              pkgs.just
              pkgs.cargo-insta
              pkgs.cargo-nextest
              pkgs.cargo-edit
              pkgs.cargo-bundle-licenses
              pkgs.pkg-config
              pkgs.openssl
              pkgs.purescript
            ]
            ++ lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.valgrind ];
            IRIS_NIGHTLY_RUSTFMT = "${nightlyRust}/bin/rustfmt";
            shellHook = ''
              repository_root="''${iris_repository_root:-$(git rev-parse --show-toplevel 2>/dev/null || pwd)}"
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
