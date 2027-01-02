# Contributing

Thank you for taking interest in contributing to Iris.

## Development tools

[`flake.nix`](flake.nix) pins Rust, Node.js, pnpm, and the development CLIs, and
[`flake.lock`](flake.lock) pins the Nix packages that provide them. With
[Nix](https://nixos.org/download/) installed and flakes enabled, run `nix develop`
from the repository root to enter the development shell, or use
`nix develop --command just <recipe>`. The shell also provides the C toolchain,
pkg-config, and OpenSSL. `just format` uses the shell's pinned nightly rustfmt.
`nix flake update` moves the packaged tools to their newest versions; the Rust
toolchain versions are set in `flake.nix`.

Amp orbs use `.agents/setup` to build the development shell and export it to every
shell in the orb. The TLA+ model checks in `.agents/scripts/tlc.sh` use the separate
`verification` shell, which provides Java. The `nbe` shell adds Lean to the
development tools. Run `nix develop .#nbe --command bash compiler-backend/functional-optimize/verification/check.sh`
to check the normalization proofs and compare the generated programs with Iris.

Before pushing a branch, run `just format` and `just licenses`, then squash any
resulting changes into the relevant commits in the branch.

## Integration tests

Run `just t compiler` (alias `just t c`) for the unified compiler integration
category. It prepares the registry package set pinned in
[`tests-integration/packages.json`](tests-integration/packages.json) and installs
Rolldown and esbuild with pnpm before starting the fixture runner. Runs write
snapshots and generated JavaScript in place, so review changed expectations with
`git diff`. JavaScript execution requires Node.js 22.12 or newer on the 22.x line.
Lowering, resolving, and LSP do not load registry packages.

`just t <category>` and `just integration` without filters compile the registry
packages once for all fixtures. Direct nextest use compiles them again for every
fixture. Prepare the packages and bundlers first:

```sh
just integration-prepare
cargo nextest run --workspace --exclude tests-compatibility --profile integration
```

Preparation downloads digest-verified archives into `target/integration-packages`.
Source sets are published atomically and are immutable; concurrent preparation
commands are serialized. Once prepared, fixtures read only local sources and run
offline. A warm preparation also requires no network. Do not put downloaded
sources into fixture directories.

### Fixture ownership and execution

Compiler fixtures live in `tests-integration/fixtures/compiler/` and enter through
`Main.purs`.

| Snapshot | Contents |
|----------|----------|
| `Main.checking.snap` | Checked types, kinds, and declaration metadata, without diagnostics |
| `Main.diagnostics.snap` | Parser, checking, foreign, and backend diagnostics for all fixture-owned modules, with stable fixture-relative paths |
| `Main.semantic.snap` | Checked semantic trees, including recovery |
| `Main.unoptimized.functional.snap` | The functional tree after conversion, or an explicit rejection |
| `Main.functional.snap` | The optimized functional tree, or an explicit rejection |

Each fixture runs all these reports; diagnostics do not skip later stages, which
also exercise compiler recovery.

Compiler fixtures compile their reachable dependencies with and without functional
optimization. `output/` holds optimized JavaScript and `output-unoptimized/` holds
the baseline. Both keep only fixture-owned modules and adjacent FFI. Registry
output and `runtime.js` are not goldens.

An optional `verify.mjs` is staged beside a fresh temporary `output/` containing
the complete generated program. Use imports such as `./output/Main/index.js` and
Node built-ins. The runner supplies ESM configuration; fixtures do not need a
`package.json`. Node runs the script directly and as minified ESM bundles built
by Rolldown and esbuild. All six runs must pass and print the same output
before `just t compiler` writes new goldens. Unoptimized scripts run in a Node
worker with a larger stack for deeply recursive inputs. They receive
`--unoptimized` so tests can distinguish optimization-specific checks such as
closure sharing from behavior that both modes must preserve.

Native fixtures compare each executable with the three JavaScript runs for its
mode and compare stdout across modes. The bundles preserve JavaScript identifiers
because runtime error messages can include them. `Main.native.snap` and
`Main.unoptimized.native.snap` record each program, stdout and allocation statistics
or the expected rejection.

Use real package modules rather than local library stand-ins. Tests that must
deliberately replace a compiler-known module can declare the module and its reason
in a fixture-local `replacements.json`:

```json
{
  "Data.Generic.Rep": "Omit representation types to test the missing representation diagnostic."
}
```

Undeclared collisions and unused replacements fail. Replacements apply only to
registry modules, never Prim or another fixture module, and do not inherit the
package's FFI.

### Formatting fixtures

Run `just t formatting` for formatter fixtures and corpus tests. Fixtures live in
`tests-integration/fixtures/formatting/`; CLI behavior is covered by end-to-end tests.
See the [formatting guide](documentation/formatting.md) for user-facing behavior.

Leading comments such as `-- @format width=40 indent=4 unicode=true` select formatting options.
Repeat the header to snapshot multiple configurations of the same source; omitted options use
the defaults. Headers are test metadata and are removed before formatting. Alternate source layouts
use separate fixtures, each with its own headers and snapshot.

`crlf=true` exercises CRLF input. `incomplete=true` requires parser-silent invalid syntax to be
rejected; `incomplete=false` requires successful formatting without parser errors.

Successful cases check syntax and token preservation, comment boundaries, whitespace, idempotence,
and cross-width consistency in both directions. Fixtures compare the query engine's declaration
index, name resolutions, and lowered semantic tree before and after formatting, requiring both
value equality and reuse of the same cached objects. Token comparisons preserve unresolved names
and qualifiers while allowing opt-in Unicode built-in spellings.

### Updating dependencies

Edit `package_set` in [`tests-integration/packages.json`](tests-integration/packages.json)
to select a version from the [registry package sets](https://github.com/purescript/registry/tree/main/package-sets).
The same file lists the root packages. Then run:

```sh
just integration-prepare
```

Preparation automatically resolves the transitive closure using that package set,
checks dependency ranges, and obtains archive SHA-256 hashes from the registry.
The generated resolution lives only in `target/integration-packages/resolutions`;
there is no lockfile to create or commit. Changing the configuration selects a new
cache entry. A cold preparation needs registry access; warm preparation and fixture
execution remain offline. Review every resulting
fixture change: real package APIs, instances, and runtime representations may
differ from earlier versions. Run all affected categories without filters before
accepting the migration. Packages with FFI that imports additional assets need an
explicit staging design; the current runner copies adjacent FFI files only.

Registry packages are development dependencies, not compiler dependencies.
Release builds do not prepare them, and release archives must not include their
sources, FFI, or generated output. Cached packages retain their license files;
any third-party code retained in fixtures still needs its own provenance review.

## Agentic Coding

See [AGENTS.md](AGENTS.md) for agentic coding guidelines written for both humans and agents.
