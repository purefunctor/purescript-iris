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
      systems = import ./nix/systems.nix;
      forEachSystem = function: lib.genAttrs systems (system: function nixpkgs.legacyPackages.${system});
    in
    {
      packages = forEachSystem (
        pkgs:
        let
          purescript-iris = pkgs.callPackage ./nix/package.nix {
            inherit (pkgs.rustPackages_1_100) rustPlatform;
          };
        in
        {
          inherit purescript-iris;
          default = purescript-iris;
        }
      );

      formatter = forEachSystem (pkgs: pkgs.nixfmt-tree);

      devShells = forEachSystem (
        pkgs:
        let
          rustBin = rust-overlay.lib.mkRustBin { } pkgs;
          rust = rustBin.stable."1.100.0".minimal.override {
            extensions = [
              "clippy"
              "rustfmt"
            ];
            targets = [ "wasm32-unknown-unknown" ];
          };
          nightlyRust = rustBin.nightly."2026-11-16".minimal.override {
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
