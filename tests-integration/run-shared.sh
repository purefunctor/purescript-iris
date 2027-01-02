#!/usr/bin/env bash
# Runs whole integration test targets, with all fixtures of a target in one process, so they share
# one compiled copy of the registry packages. Takes Cargo target options such as `--test compiler`.
#
# Exits 75 when a fixture crashed or hung, which ends the other fixtures in its process too. The
# caller then runs the targets with nextest, which gives each fixture its own process.

set -uo pipefail

directory="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
binaries="$(
  cargo nextest list --workspace --exclude tests-compatibility "$@" \
    --list-type binaries-only --message-format json --cargo-quiet |
    node --input-type=module --eval '
      import fs from "node:fs";
      const binaries = Object.values(JSON.parse(fs.readFileSync(0, "utf8"))["rust-binaries"]);
      const integration = binaries.filter((binary) => binary["package-id"].includes("/tests-integration#"));
      for (const binary of integration) console.log(`${binary["binary-name"]}\t${binary["binary-path"]}`);
    '
)" || exit

log="$(mktemp)"
trap 'rm -f "$log"' EXIT
result=0
while IFS=$'\t' read -r name binary; do
  status=0
  case $name in
    compiler|native) limit=600 ;;
    *) limit=300 ;;
  esac
  (cd "$directory" && timeout "$limit" "$binary" --format=terse) > "$log" 2>&1 < /dev/null || status=$?
  case $status in
    0) echo "$name: $(grep '^test result: ' "$log")" ;;
    101)
      grep -vE '^[.F]*$|^running [0-9]+ tests?$' "$log"
      result=101
      ;;
    *)
      echo "$name: a fixture crashed or hung; running each fixture in its own process" >&2
      exit 75
      ;;
  esac
done <<< "$binaries"
exit $result
