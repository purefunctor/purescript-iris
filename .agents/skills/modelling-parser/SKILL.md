---
name: modelling-parser
description: Models Iris parser rule costs and checks type precedence. Use when investigating recursive grammar rules, repeated lookahead, speculation, or a proposed iterative parser in compiler-frontend/parsing.
---

# Modelling parser rules

Run `python3 .agents/skills/modelling-parser/scripts/run.py` from the workspace root with Python 3.11+ and the repository Rust toolchain. It checks type chains, measures 14 nesting patterns at depths 16 and 128, then profiles the parser fixtures. Pass a directory to replace the fixtures with all `.purs` files beneath it. Use identical inputs for comparisons.

For an experiment, keep the checkout as the reference. Pass `--candidate` pointing at a trusted copy of `compiler-frontend/parsing/src` with the experimental changes. The runner compiles and executes that copy with the checkout's dependencies. It compares node IDs, kinds and ranges, token kinds and ranges, and ordered diagnostic offsets, positions and messages against the checkout on the nesting probes and corpus. With no candidate this checks the instrumentation itself. Run the parser tests separately for incomplete input coverage.

## Check precedence before measuring

`scripts/model.rs` enumerates all 21,845 sequences of zero through seven prefixes from `A ->`, `A =>`, `forall a.` and `A ::` followed by `A`. The oracle splits at `::`, nests the other prefixes to the right inside each segment, then associates the segments to the right. It checks the projected tree, including constructor and binding leaves, and rejects diagnostics. `R`, `C`, `F` and `K` open arrow, constraint, forall and kind annotation nodes. `)` closes a node. For `A -> A :: A`, `KRAA)A)` means `(A -> A) :: A`. If the parser disagrees, check the first failing source and the intended grammar before changing the oracle. This bound excludes parentheses, records, operators and error recovery.

## Read the cost model

Rule entry pushes a frame and return pops it. Each operation counts against the active rule, including work later discarded. Depth counts simultaneous Rust grammar invocations, excluding explicit heap continuations and parser primitives. Compare the two probe depths to distinguish growing chains from loops. Depth is not a byte count or an unbounded stack-safety proof.

The table ranks rules by adjacent `nth` calls with the same position and offset, resetting at calls, returns and rewinds. It also includes every rule that rewound tokens. `starts` and `cancelled` count marker operations. Direct `open` calls for known nodes bypass markers. A marker can start and finish in different rules. Total advances must equal layout tokens plus rewound tokens. Use these counts to pick a candidate, then use `measuring-performance` on the uninstrumented change. Repeated lookups may already compile away.

## Keep the probes aligned

Last checked at `61b0f19fbfecbfae78e3b592df8827552115bc0c` with Rust 1.99.1. After changes to `compiler-frontend/parsing/src`, check `scripts/run.py` against free rules taking `p: &Parser` or `p: &mut Parser` first, `Parser::{nth,advance,start,rewind}` and `NodeMarker::cancel` in `parser.rs`. Check the oracle against `parser/types.rs` (`type_`, `type_chain`, `finish_arrow`) and the tree projection against `builder.rs`. To test sensitivity in a scratch candidate, replace the `RIGHT_ARROW` arm body in `finish_arrow` with `{ p.consume(); type_(p); m.end(p, SyntaxKind::TypeArrow); return false; }`. Expect `A -> A :: A` to fail. Rerun on the original and advance the sync commit only after checking the correspondence.
