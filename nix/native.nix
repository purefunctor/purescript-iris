{ pkgs, iris }:
let
  inherit (pkgs) lib llvmPackages;
  inherit (lib) concatMapStringsSep escapeShellArg escapeShellArgs;
  linux = pkgs.stdenv.hostPlatform.isLinux;

  install =
    name: dep:
    if dep.type == "local" then
      ""
    else if dep.type == "registry" then
      let
        archive = pkgs.fetchurl {
          url = "https://packages.registry.purescript.org/${name}/${dep.version}.tar.gz";
          hash = dep.integrity;
        };
        target = escapeShellArg ".spago/p/${name}-${dep.version}";
      in
      ''
        mkdir -p ${target}
        tar -xzf ${archive} --strip-components=1 -C ${target}
      ''
    else if dep.type == "git" then
      let
        checkout = builtins.fetchGit {
          inherit (dep) url rev;
          allRefs = true;
        };
      in
      ''
        mkdir -p ${escapeShellArg ".spago/p/${name}"}
        cp -R ${checkout} ${escapeShellArg ".spago/p/${name}/${dep.rev}"}
      ''
    else
      throw "Unsupported Spago dependency ${name}: ${dep.type}";

  emitNative =
    {
      src,
      package ? null,
    }:
    let
      lock = "${src}/spago.lock";
      dependencies =
        if builtins.pathExists lock then (builtins.fromJSON (builtins.readFile lock)).packages else { };
      fetch = pkgs.writeShellScript "iris-fetch" ''
        set -eu
        test "$1" = fetch
        ${lib.concatStringsSep "\n" (lib.mapAttrsToList install dependencies)}
      '';
    in
    pkgs.runCommand "iris-native-sources"
      {
        nativeBuildInputs = [
          iris
          pkgs.jq
        ];
        IRIS_SPAGO = fetch;
      }
      ''
        cp -R ${src} workspace
        chmod -R u+w workspace
        cd workspace
        rm -rf .spago
        iris build --backend native --emit-only --quiet --output "$TMPDIR/generated" \
          ${lib.optionalString (package != null) "--package ${escapeShellArg package}"}
        mv "$TMPDIR"/generated/native/*.build "$out"
        jq --arg prefix "$PWD/" '
          .foreign[].sources[] |= (if startswith($prefix) then "workspace/" + ltrimstr($prefix) else . end)
        ' "$out/build.json" > "$out/plan.json"
        mv "$out/plan.json" "$out/build.json"
        cd ..
        jq --raw-output0 '.foreign[].sources[] | select(startswith("workspace/"))' "$out/build.json" \
          | xargs -0 -r cp --parents -t "$out"
        find workspace -type f \( -name '*.h' -o -name '*.inc' \) -exec cp --parents -t "$out" {} +
      '';

  pkgFlags =
    mode: packages:
    lib.optionalString (packages != [ ]) ''
      pkg_flags=$(pkg-config --${mode} ${escapeShellArgs packages})
    '';

  buildNativeOutput =
    {
      directory,
      buildInputs ? [ ],
    }:
    let
      plan = builtins.fromJSON (builtins.readFile "${directory}/build.json");
      file =
        name:
        builtins.path {
          path = "${directory}/${name}";
          name = baseNameOf name;
        };
      tools = {
        nativeBuildInputs = [
          llvmPackages.clang
          pkgs.pkg-config
        ];
        inherit buildInputs;
      };
      runtime = pkgs.runCommand "iris-runtime.o" { nativeBuildInputs = [ llvmPackages.clang ]; } ''
        ln -s ${file "iris.h"} iris.h
        clang -O2 -flto -fexceptions -I. -c ${file "runtime.c"} -o "$out"
      '';
      jobs = lib.unique (
        lib.concatMap (
          unit:
          map (source: {
            inherit source;
            inherit (unit) package compile pkg_config;
          }) (builtins.filter (s: !lib.hasSuffix ".h" s) unit.sources)
        ) plan.foreign
      );
      object =
        job:
        let
          filename = baseNameOf job.source;
          source = if lib.hasPrefix "/" job.source then job.source else "${directory}/${job.source}";
          inputs = builtins.path {
            name = "source";
            path = dirOf source;
            filter =
              path: type:
              type == "directory" || path == source || lib.hasSuffix ".h" path || lib.hasSuffix ".inc" path;
          };
          units = builtins.filter (unit: builtins.elem job.source unit.sources) plan.foreign;
          headers = lib.optionals (lib.hasSuffix ".c" job.source || lib.hasSuffix ".m" job.source) (
            lib.concatMap (unit: [
              "-include"
              (file unit.header)
            ]) units
          );
          name = if job.package == null then "bundled" else job.package;
        in
        pkgs.runCommand (lib.strings.sanitizeDerivationName "iris-${name}-${filename}.o") tools ''
          ln -s ${file "iris.h"} iris.h
          pkg_flags=
          ${pkgFlags "cflags" job.pkg_config}
          clang -O2 -flto -fexceptions -I. ${escapeShellArgs (headers ++ job.compile)} $pkg_flags \
            -c ${escapeShellArg "${inputs}/${filename}"} -o "$out"
        '';
      link = unit: ''
        pkg_flags=
        ${pkgFlags "libs" unit.pkg_config}
        libs+=(${escapeShellArgs unit.link} $pkg_flags)
      '';
    in
    assert plan.platform == (if linux then "linux" else "macos");
    pkgs.runCommand "iris-${plan.entry}"
      (
        tools
        // {
          nativeBuildInputs = tools.nativeBuildInputs ++ lib.optional linux llvmPackages.lld;
          meta.mainProgram = plan.entry;
        }
      )
      ''
        mkdir -p "$out/bin"
        libs=()
        ${concatMapStringsSep "\n" link plan.foreign}
        clang -O2 -flto -Wno-override-module ${lib.optionalString linux "-fuse-ld=lld -Wl,--lto-partitions=8"} \
          ${file "program.ll"} ${runtime} ${escapeShellArgs (map object jobs)} \
          -o "$out/bin/"${escapeShellArg plan.entry} "''${libs[@]}" -lm
      '';
in
{
  inherit emitNative buildNativeOutput;
  buildNative =
    {
      src,
      package ? null,
      buildInputs ? [ ],
    }:
    buildNativeOutput {
      directory = emitNative { inherit src package; };
      inherit buildInputs;
    };
}
