# Iris

Iris is an incremental PureScript compiler written in Rust.

## Repository

- `compiler-core` provides shared infrastructure, the build engine and interning.
- `compiler-frontend` handles lexing, parsing, lowering, resolution and type checking.
- `compiler-backend` generates code.
- `compiler-services` provides language and editor services.
- `compiler-executable` contains executable entry points.
- `tests-integration` owns source fixtures and compiler snapshots.
- `tests-e2e` tests CLI and development environment contracts.
- `tests-compatibility` checks package-set compatibility and measures performance.

The type checker lives in `compiler-frontend/checking`. The `iris-cli` package builds the `iris` executable.

Nested `AGENTS.md` files describe subsystem-specific contracts.

## Engineering history

Commits carry an `Amp-Thread-ID` trailer linking to the originating conversation. Consult these threads for design decisions, implementation rationale and non-obvious constraints.

Search previous Amp threads for related work before undertaking substantial redesigns or optimisation experiments. Rejected approaches and their measurements may exist only in conversation history.

## Compiler correctness

Iris supports compilation and editor introspection over the same infrastructure. Preserve incremental reuse and meaningful intermediate results for incomplete and erroneous programs.

Treat a reported bug as one example of a violated semantic rule. Exercise nearby cases that distinguish the rule from the example.

Use `purs` as a reference for existing PureScript behaviour. The development shell provides `purs` 0.15.15 on `PATH`; do not install it from npm. Investigate disagreements rather than assuming either implementation is correct.

Acceptance, inference, diagnostics, elaboration and execution are distinct observations. Verify those affected by the change. When runtime behaviour can change, execute the generated program.

## Verification

- Test local algorithm invariants beside their implementation.
- Use `just t <category> [filters...]` for compiler fixtures. This regenerates expectations in place; inspect the resulting diff.
- Use `just e2e` for external behaviour.
- Use CodSpeed to track performance and the repository skills for compatibility and formal verification.

### Preflight checks

- Before shipping, push a temporary remote branch and run CI on it with `gh workflow run ci.yml --ref <branch>`, then delete the remote branch once the change ships. Opening or updating a pull request triggers CI automatically. CI runs on Linux only.
- Skip preflight CI when the change cannot affect a build or a test (such as documentation or agent-config edits), and tell the user why.
- Test on macOS or Windows only when the change can behave differently there, such as native code generation, linking, paths, processes, or file watching. Start the tests by hand on the pushed branch and select the affected ones with a nextest filterset, or omit `filter` to run every test:

  ```bash
  gh workflow run tests.yml --ref <branch> -f platform=macos-latest -f filter='package(native) | binary(native)'
  gh workflow run tests.yml --ref <branch> -f platform=windows-latest -f filter='package(tests-e2e)'
  ```

- GitHub cancels a macOS job that waits 15 minutes for a machine. When that happens, or when you need to debug on macOS, run the affected tests on a Mac satellite started from the orb.
- Tell the user which platforms you tested.

## Rust conventions

- Use descriptive names and established domain terminology.
- Use concrete type names in inherent implementations. Reserve `Self` for traits and trait implementations.
- Keep fluent expressions together when each call fits on one line. Bind before collecting multi-line closures.
- Do not introduce new comments or documentation. Update existing comments and documentation when changes make them inaccurate.

## Commits

Keep commits atomic. Use imperative, sentence-cased titles.

```text
Add failing test case for overlapping instances
Fix inference for do expressions with final let
```

Run `just format` and `just licenses` before merging a branch, and squash any resulting changes into the relevant commits.

Land branches on `main` through merge commits. Use `[category] description`, where the category is the owning crate, `agents`, `meta`, or `ci`.

```text
[checking] Preserve type variable names in instance members
[agents] Simplify repository guidance
```
