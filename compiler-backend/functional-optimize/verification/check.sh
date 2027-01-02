#!/usr/bin/env bash
set -euo pipefail

root=$(git rev-parse --show-toplevel)
iris=${IRIS:-$root/target/debug/iris}
cd "$(dirname "$0")"

check() {
  local file=$1
  shift
  printf '%s\n' "$file"
  lean -DwarningAsError=true -o "$work/$file.olean" "$file.lean"
  { printf 'import %s\n' "$file"; printf '#print axioms Nbe.%s\n' "$@"; } |
    lean -DwarningAsError=true --stdin
}

lean --version
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export LEAN_PATH="$work"

check Kernel Kernel.normalize_sound
check Portable Portable.normalize_sound Portable.normalize_failFree Portable.normalize_strict \
  Portable.unused_fail_dropped Portable.normalize_agrees Portable.optimize_sound \
  Portable.optimize_strict Portable.optimize_agrees
check Strict Strict.normalize_strict Strict.unused_differs Strict.diverge_unrelated \
  Strict.apply_section Strict.partial_section Strict.short_iff
check Library Library.apply_append Library.resolve_sound Library.optimize_sound Library.optimize_strict
check Boundary Boundary.add_fold_sound Boundary.mul_fold_sound Boundary.move_literal \
  Boundary.search_budget Boundary.add_search_sound Boundary.mul_search_sound \
  Boundary.miss_spends_budget Boundary.append_fold_sound \
  Boundary.append_fold_literal Boundary.unguarded_regroups Boundary.regroup_differs Boundary.guarded_rejects
check Lookup Lookup.predict_sound Lookup.strict_lookup
check Match decidePat_sound select_sound select_hit_stable guard_hit_sound planGuards_sound chain_total andGuards_sound
check Place place_sound instantiate_sound apply_let_sound split_pair_sound quote_sound quote_observe

if [[ -z ${IRIS:-} ]]; then
  cargo build --locked -p iris-cli
fi

mkdir "$work/src"
cat > "$work/src/Functions.purs" <<'PURS'
-- @inline export visible always
-- @inline export opaque never
module Functions where

visible :: Boolean -> Boolean
visible b = if b then false else true

opaque :: Boolean -> Boolean
opaque b = if b then false else true
PURS
lean -DwarningAsError=true --run Probe.lean > "$work/src/Main.purs" || {
  cat "$work/src/Main.purs" >&2
  exit 1
}
printf 'package:\n  name: nbe-check\n  dependencies: []\nworkspace: {}\n' > "$work/spago.yaml"
(
  cd "$work"
  RUST_MIN_STACK=67108864 "$iris" build -q
  node --input-type=module <<'JS'
import { deepStrictEqual, strictEqual, throws } from 'node:assert';
import { readFileSync } from 'node:fs';
import * as probes from './output/Main/index.js';

const failure = new Error('unused argument');
throws(() => probes.unused(() => { throw failure; }), error => error === failure);
strictEqual(probes.unused(x => x), false);

const source = readFileSync('src/Main.purs', 'utf8');
const expected = [...source.matchAll(/^-- (.*)$/gm)];
strictEqual(expected.length, 680);
const inputs = [false, true];
for (const [index, [, bits]] of expected.entries()) {
  const name = `probe${index}`;
  const results = inputs.flatMap(a => inputs.map(b => probes[name](a)(b)));
  deepStrictEqual(results, JSON.parse(bits), name);
}
console.log(`${expected.length} functions matched Lean on all four inputs`);
JS
)
