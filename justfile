_default:
    just --list

set positional-arguments

[doc("Generate coverage for local tests")]
coverage:
  cargo llvm-cov clean --workspace
  just integration-prepare
  cargo llvm-cov nextest --no-report
  cargo llvm-cov nextest --no-report -p tests-integration

[doc("Generate coverage with the package set")]
coverage-full: coverage
  cargo llvm-cov nextest --no-report -p tests-compatibility

[doc("Generate coverage report for Codecov")]
coverage-codecov:
  cargo llvm-cov report --codecov --output-path codecov.json

[doc("Generate coverage report as HTML")]
coverage-html:
  cargo llvm-cov report --html

[doc("Prepare locked registry sources for integration tests")]
@integration-prepare:
  cargo build -q --workspace --exclude tests-compatibility --bin tests-support
  "${CARGO_TARGET_DIR:-target}/debug/tests-support" prepare tests-integration/packages.json target/integration-packages

integration *args: integration-prepare
  #!/usr/bin/env bash
  set -uo pipefail
  if [[ $# -eq 0 ]]; then
    bash tests-integration/run-shared.sh --lib --tests
    status=$?
    [[ $status -eq 75 ]] || exit $status
  fi
  cargo nextest run --workspace --exclude tests-compatibility --profile integration "$@" --status-level=fail --final-status-level=fail --failure-output=final

[doc("Install end-to-end test tools and populate the Spago registry cache")]
@e2e-prepare:
  pnpm --dir tests-e2e/tools install --frozen-lockfile
  node tests-e2e/tools/prepare-spago.mjs

[doc("Run end-to-end tests")]
@e2e *args="":
  cargo nextest run --workspace --exclude tests-compatibility -E 'package(tests-e2e)' -j 1 "$@"

[doc("Run integration tests and update expectations in place: compiler (c)|lowering (l)|resolving (r)|lsp|docs|formatting|sourcemap|library|refactor|native")]
t category *filters: integration-prepare
  #!/usr/bin/env bash
  set -uo pipefail
  shift
  case "{{category}}" in
    c|compiler) targets=(--test compiler) ;;
    l|lowering) targets=(--test lowering --test lowering_unit) ;;
    r|resolving) targets=(--test resolving) ;;
    lsp|docs|formatting|sourcemap|library|refactor|native) targets=(--test "{{category}}") ;;
    *) echo "unknown category '{{category}}', expected: compiler (c)|lowering (l)|resolving (r)|lsp|docs|formatting|sourcemap|library|refactor|native" >&2; exit 2 ;;
  esac
  export INSTA_UPDATE=always
  status=75
  if [[ $# -eq 0 ]]; then
    bash tests-integration/run-shared.sh "${targets[@]}"
    status=$?
  fi
  if [[ $status -eq 75 ]]; then
    cargo nextest run --workspace --exclude tests-compatibility \
      --profile integration "${targets[@]}" "$@" \
      --status-level=fail --final-status-level=fail --failure-output=final
    status=$?
  fi
  git status --short -- tests-integration library
  exit $status

[doc("Run package-set benchmarks (e.g. just bench --bench checking_single_core)")]
@bench *args="":
  cargo criterion -p tests-compatibility "$@"

[doc("Compare package compatibility with a base revision using release builds")]
@compatibility base="origin/main":
  bash .agents/skills/running-compatibility-checks/scripts/run.sh {{quote(base)}}

[doc("Compare instructions, allocations, and wall time with a base revision")]
@perf base="origin/main":
  bash .agents/skills/measuring-performance/scripts/run.sh {{quote(base)}}

[doc("Apply clippy fixes and format")]
fix:
  cargo clippy --workspace --fix && cargo fmt

[doc("Update THIRDPARTY.toml")]
[working-directory: 'compiler-executable/iris-cli']
licenses:
  cargo bundle-licenses --prefer MIT -o ../../THIRDPARTY.toml

[doc("Update the release version and third-party licenses")]
prepare-release version:
  cargo set-version --package iris-cli "{{version}}"
  just licenses

[doc("Format imports with module granularity")]
@format *args="":
  RUSTFMT="${IRIS_NIGHTLY_RUSTFMT:?set by the development shell; run nix develop}" cargo fmt {{args}} -- --config imports_granularity=Module

[doc("Preview compilation progress and watch summaries")]
@progress-examples:
  cargo run -q -p iris-progress --example compilation
  cargo run -q -p iris-progress --example watch

[doc("Regenerate the language server configuration JSON Schema")]
@configuration-schema:
  cargo run -q -p iris-configuration --features schema --example export-schema

[doc("Regenerate the native backend's Unicode case tables")]
native-case-tables:
  #!/usr/bin/env bash
  set -euo pipefail
  directory="$(mktemp -d)"
  trap 'rm -rf "$directory"' EXIT
  for file in UnicodeData.txt SpecialCasing.txt DerivedCoreProperties.txt; do
    curl --fail --silent --show-error --location --output "$directory/$file" \
      "https://www.unicode.org/Public/17.0.0/ucd/$file"
  done
  cargo run -q -p native --example export-case-tables -- "$directory"

[doc("Check the native backend's number printing arithmetic for every finite double")]
@native-number-check:
  python3 compiler-backend/native/verification/check-number-printing.py
