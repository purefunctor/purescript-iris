---
name: verifying-nbe
description: Checks Iris normalization by evaluation against Lean models and generated PureScript programs. Use when changing closure instantiation, quotation, pattern decisions, primitive sections, literal folding or strict binding placement in compiler-backend/functional-optimize/src/normalize.
---

# Verifying NbE

An inlined call must preserve results, evaluation order, sharing and exceptions. JavaScript `this` is unspecified for PureScript calls. Compare getter and callback order without asserting a receiver.

## Check a change

Run from the repository root. The `nbe` shell adds the Lean version pinned by `flake.lock` to the development tools.

```sh
unset IRIS
nix develop .#nbe --command bash compiler-backend/functional-optimize/verification/check.sh
just t compiler 1798670462 1798794083 1798524768 1798667348 1798817716 1798819835 1798817500 1798823865 1798825504 1792887683 1792887743 1793117315 1793117316 1798811868 1798793863 1798842636
just t sourcemap 1792293300
just t native 1798603300
```

The script checks the theorems with warnings as errors, prints their axioms, builds Iris and compares its JavaScript with Lean on four input pairs per generated function, including visible and opaque imports. Only `propext`, `Quot.sound` and `Classical.choice` are expected. Set `IRIS` to an absolute binary path only to replay a specific build. Inspect the fixture diffs, including the functional trees and generated JavaScript. The fixtures also exercise esbuild and Rolldown.

## What the proofs cover

The models in `compiler-backend/functional-optimize/verification` were checked against `0f93a3db22abeb97029daa03be242da1725f8098`. Paths below are relative to `compiler-backend/functional-optimize/src/normalize`.

- `Kernel.lean`: `normalize_sound` proves equal denotations for open, typed terms with Booleans, products, functions, branches and lets. Compare `evaluate` and `reify` with `evaluate.rs::expression`, `apply.rs::instantiate` and `quote.rs::quote`. `Probe.lean` renders source terms and uses the normalized terms for expected results.
- `Portable.lean` models the planned portable tree, which has no Rust counterpart yet: `BitVec 32` integers with wrapping addition, multiplication and equality, products, binary sums with a tag test and field reads, functions, lets, branches and `fail`. `normalize_sound` proves equal total denotations, where `fail` and a field read on the wrong constructor denote a fixed value. `optimize_sound` unfolds globals one level under any acceptance predicate on the result, given definitions that match the environment; a global without a definition stays opaque. The model inlines every let and does not cover sharing, evaluation counts, recursion or effects.
- For Boolean observations, `normalize_strict` and `optimize_strict` keep the strict result of a term without `fail`, following *Fast and Loose Reasoning is Morally Correct*, and `normalize_agrees` and `optimize_agrees` keep the result of any term whenever both versions succeed. `unused_fail_dropped` shows the intended exception. Before the Rust normalizer lands, prove that `normalize` never introduces failure, and the same for `optimize` given definitions that evaluate strictly to the environment's values: a global defined as `fail` otherwise fails after unfolding. Wrong-constructor reads succeed in the strict evaluator too, so lowering and every later pass must keep each read behind its tag test.
- `Library.lean`: `optimize_sound` allows any size policy if each visible definition denotes the same value as its reference. `optimize_strict` also requires related inputs. Check `apply.rs::apply_global` against this premise: a library rule must justify its result independently of the inlining budget. The probes check results, not whether a directive fired.
- `Strict.lean`: `normalize_strict` transfers Boolean equality to a strict evaluator that can fail. Following *Fast and Loose Reasoning is Morally Correct*, each callback must return related results on related inputs. Without that premise, `unused_differs` shows why dropping an unused argument can hide failure. The script compiles this term and checks both a total and a throwing callback.
- `apply_section` and `partial_section` in `Strict.lean` model evaluating the left operand when forming a partial application. `short_iff` requires the right operand to succeed whenever short-circuiting skips it. The model cannot observe side effects. Compare `apply.rs::reduce_call` and `quote.rs::quote` with the strict callback and section fixtures, including how often each operand runs.
- `Match.lean`: `decidePat_sound`, `select_sound` and `select_hit_stable` cover ordered, unguarded patterns given stable scrutinee flags. Compare `branch.rs::decide`, `match_pattern` and `case`. An undecided pattern must remain possible. In particular, different constructors can share a JavaScript tag name.
- `guard_hit_sound` and `planGuards_sound` in `Match.lean` preserve the order of Boolean guard events, failure and fallthrough. A static guard must succeed without events. `chain_total` requires a known true guard when there is no fallback. Compare `evaluate.rs::guards` and `branch.rs::case`. The model assumes the static classification and does not cover pattern guards or repeated fallthrough across alternatives.
- `andGuards_sound` in `Match.lean` combines consecutive Boolean guards using short-circuiting conjunction. Check fixture 1798811868: the first false or failing guard must stop the remaining tests.
- `Boundary.lean`: `add_fold_sound` and `mul_fold_sound` justify regrouping adjacent literals under wrapping 32-bit addition and multiplication. Compare the operator whitelist in `primitive.rs::binary` with `fold_boundary`. The proof does not cover the other operations in `fold_integer`. Check `successiveShifts` and `leftAssociated` in fixtures 1793117315 and 1793117316: folding two literal operands does not imply that the operation is associative.
- `add_search_sound` and `mul_search_sound` cover the search across dynamic operands. Only the literal may move. Both retries use the budget left by the failed search, as `miss_spends_budget` demonstrates. Check callback order and failure in `separatedSum` and `separatedProduct` in fixture 1792887743 and the source positions of both remaining operands in `offsets` in 1792293300.
- `append_fold_sound` preserves events and failure for bounded strings. Check `plain_string` before regrouping across a suffix: `regroup_differs` shows how an overflowing append can otherwise move past a callback. `append_fold_literal` requires the folding limit to fit the runtime maximum. Count UTF-16 units, not bytes.
- `Place.lean`: `place_sound`, `instantiate_sound`, `quote_sound` and `quote_observe` cover single-use, capture-free placement, including observable order and failure. Compare `place.rs::walk` and `place` with `../normalize.rs::strict`. Rust uses fresh IDs and additional barriers for effects, adapters and imported bindings.
- `Lookup.lean`: `predict_sound` distinguishes an unknown slot from a known miss. `strict_lookup` assumes that construction still runs and the recorded facts describe the array at lookup time. Compare `primitive.rs::array_lookup` and `../normalize.rs::array_items` with fixture 1798793863. Even a miss must preserve a throwing initializer. A hit must preserve the identity of a shared element.
- `apply_let_sound` in `Place.lean` requires the binder to be fresh for the argument. Compare `apply.rs::reduce_call` and `evaluate.rs::application`. Check getter order in `relayed`, `aliased` and `direct` in fixture 1798794083.
- `split_pair_sound` in `Place.lean` moves leading lets outside a strict pair match. Their binders must be fresh for the body, and binding the first field must not capture a reference in the second. Compare `../normalize.rs::collect_lets` and `apply.rs::split_fields`. Check `discard` in fixture 1798825504: even an unused field can throw. The proof covers pairs, not arbitrary constructors or records.

These are independent proofs about the models. They do not verify the Rust translation, stability classification, physical sharing, recursion, imports, fuel, cost limits, full effects or the JavaScript backend. Do not assume that every functional expression terminates or that foreign calls are pure.

## Diagnose a failure

In a scratch checkout, swapping the two known Boolean branches in `expression` makes `probe0` return the first argument instead of the second. Restore the original rules and rerun the checks. In Lean, treating a different constructor with the same name as a definite mismatch breaks the matching proof.

For a failed probe, find its index in the iteration order of `Probe.lean::main` and compare the emitted source, functional tree and JavaScript against `purs`. For a failed proof, compare the changed reduction with the model and its premises before changing the theorem. Keep a real counterexample as a fixture. Review all changes since the recorded revision and advance it only after checking the correspondence and rerunning both commands.
