#!/usr/bin/env bash
set -euo pipefail

root=$(git rev-parse --show-toplevel)
iris=${IRIS:-$root/target/debug/iris}
cd "$(dirname "$0")"

check() {
  local file=$1
  shift
  printf '%s\n' "$file"
  { cat "$file.lean"; printf '\n#print axioms Nbe.%s\n' "$@"; } |
    lean -DwarningAsError=true --stdin
}

lean --version
check Kernel Kernel.normalize_sound
check Match decidePat_sound select_sound select_hit_stable
check Place place_sound instantiate_sound apply_let_sound quote_sound quote_observe

if [[ -z ${IRIS:-} ]]; then
  cargo build --locked -p iris-cli
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/src"
lean -DwarningAsError=true -o "$work/Kernel.olean" Kernel.lean
LEAN_PATH="$work" lean -DwarningAsError=true --run Probe.lean > "$work/src/Main.purs" || {
  cat "$work/src/Main.purs" >&2
  exit 1
}
printf 'package:\n  name: nbe-check\n  dependencies: []\nworkspace: {}\n' > "$work/spago.yaml"
(
  cd "$work"
  RUST_MIN_STACK=67108864 "$iris" build -q
  node --input-type=module <<'JS'
import { deepStrictEqual, strictEqual } from 'node:assert';
import { readFileSync } from 'node:fs';
import * as probes from './output/Main/index.js';

const source = readFileSync('src/Main.purs', 'utf8');
const expected = [...source.matchAll(/^-- (.*)$/gm)];
strictEqual(expected.length, 640);
const inputs = [false, true];
for (const [index, [, bits]] of expected.entries()) {
  const name = `probe${index}`;
  const results = inputs.flatMap(a => inputs.map(b => probes[name](a)(b)));
  deepStrictEqual(results, JSON.parse(bits), name);
}
console.log(`${expected.length} functions matched Lean on all four inputs`);
JS
)
