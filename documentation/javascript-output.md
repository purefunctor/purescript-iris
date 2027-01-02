# JavaScript output: runtime representations and differential reviews

This guide describes the JavaScript that Iris emits. It does not describe the compiler's internal
architecture or a stable cross-compiler ABI. Use it to know what to look for in
`output/<Module>/index.js` when you review output against purs. The shapes below are current Iris
conventions. purs can produce different shapes, and future Iris backends need not use these ones.
Iris JavaScript targets ES2022 and Node.js 22 or newer.

## Values and calls

### Runtime representations

| PureScript value                                            | JavaScript value                                                         |
| ----------------------------------------------------------- | ------------------------------------------------------------------------ |
| Nullary data constructor, including singletons like `Proxy` | String that contains the constructor name                                |
| Fully applied constructor with arguments                    | Plain object with a string `tag` and positional `_1`, `_2`, … properties |
| Unapplied or partially applied constructor                  | Curried function that returns that object                                |
| Newtype                                                     | The underlying value, with no wrapper                                    |
| First-class newtype constructor                             | Identity function                                                        |
| Record                                                      | Plain object                                                             |
| `Array`                                                     | JavaScript array                                                         |
| `Int`                                                       | JavaScript number, coerced to 32 bits with `\| 0`                        |
| `Number`                                                    | JavaScript number                                                        |
| `String` and `Char`                                         | JavaScript string                                                        |
| `Boolean`                                                   | JavaScript boolean                                                       |

- Pattern matches compare a nullary string or an object's `tag`, then read the positional
  properties. Check the producer and every consumer before you judge a representation difference.
- Newtype erasure does not mean that an arbitrary foreign value satisfies the newtype's source type.
- Record selection reads a property. A record update, including a nested update, creates a new
  object from a spread and replacement properties. Iris can reduce a record builder to an object
  literal or a sequence of assignments to a private copy of the input. Iris emits `__proto__` as a
  computed property, so the field does not set the prototype. Spread copies only own enumerable
  properties, so review FFI objects with inherited or non-enumerable fields separately.
- `| 0` marks `Int` literals and `Int` arithmetic. It does not mean a different source-level numeric
  type.

### Inlined primitive operations

Iris can emit a JavaScript operator when it knows the Prelude operation, its arguments and the
canonical instance. Inlining can expose these through a local binding, a partial application or an
imported function. If the dictionary is still unknown, Iris keeps the call. A custom instance uses
its own implementation.

| PureScript          | Operand types                                | JavaScript                            |
| ------------------- | -------------------------------------------- | ------------------------------------- |
| `not`, `&&`, `\|\|` | `Boolean`                                    | `!`, `&&`, `\|\|`                     |
| `+`, `-`, `*`       | `Int`                                        | `left + right \| 0`, and so on        |
| `negate`            | `Int`                                        | `-value \| 0`                         |
| `negate`            | `Number`                                     | `-value`                              |
| `+`, `-`, `*`, `/`  | `Number`                                     | `+`, `-`, `*`, `/`                    |
| `<>`                | `String`                                     | `+`                                   |
| `==`, `/=`          | `Boolean`, `Int`, `Number`, `Char`, `String` | `===`, `!==`                          |
| `<`, `<=`           | `Boolean`, `Int`, `Number`, `Char`, `String` | `<`, `<=`                             |
| `>`, `>=`           | `Boolean`, `Int`, `Char`, `String`           | `>`, `>=`                             |
| `>`, `>=`           | `Number`                                     | `!(left <= right)`, `!(left < right)` |

- `&&` and `||` evaluate the right operand only when the left operand does not decide the result. A
  call to `conj` or `disj` that Iris does not inline evaluates both operands. purs inlines these
  operators the same way.
- Each comparison and arithmetic operator returns the same result as the Prelude function or class
  member it replaces. Prelude's `Number` `compare` returns `GT` when either operand is `NaN`, so
  `greaterThan` and `greaterThanOrEq` return `true`. The negated forms for `Number` `>` and `>=`
  keep that result. purs and purescript-backend-optimizer emit `>` and `>=`, which return `false`.
- `Number` `negate` is the exception. It matches purs and purescript-backend-optimizer instead of
  Prelude's definition, `zero - value`. Negating positive zero gives negative zero, and negating
  negative zero gives positive zero, also when Iris folds a literal. Source `-0.0` resolves through
  `negate` and evaluates to negative zero, so `1.0 / (-0.0)` is `-Infinity`
  ([issue #614](https://github.com/purefunctor/purescript-iris/issues/614)). Prelude's `0.0 - 0.0`
  is positive zero. Generic or custom `Ring` dictionaries keep their own `negate` behavior.

### Functions, dictionaries, and effects

- PureScript functions and applications are curried. Iris can emit a multi-argument function for a
  private binding when every use supplies exactly its parameters. If every call supplies trivial
  evidence for all implicit parameters and the function uses none of them, Iris drops those
  parameters and arguments. Recognized
  `Data.Function.Uncurried` `mkFn` and `runFn` uses also emit multi-argument functions and calls.
  When an application disappears, check where its arguments run. For example, `partial` in the
  [cross-module fixture](../tests-integration/fixtures/compiler/1798309739_cross_module_specialization/output/Main/index.js)
  evaluates `observe` once and uses the result twice. `discarded` still evaluates `observe` in the
  selected branch even though the result is unused.
- A class instance dictionary is an object with one property per member. A superclass entry is a
  zero-argument function that returns the superclass dictionary. A class member selector reads a
  property from a dictionary. Synthesized `IsSymbol` and `Reflectable` evidence has `reflectSymbol`
  and `reflectType` functions. Trivial evidence is an empty object.
- Iris substitutes a `let` binding into its single use only when the use runs at most as often as
  the binding. A use inside a lambda, or inside an `Effect` action that is constructed rather than
  run in place, keeps the binding, so a returned closure or action does not repeat the work on each
  call. Literals, constructors, locals, evidence, and non-recursive globals are substituted
  everywhere. A single-use lambda is substituted even into a lambda, as purescript-backend-optimizer
  does, so composition such as `f >>> g` stays a direct expression.
- Iris can share a repeated closed dictionary or member selection as a generated module-level value.
  This moves its construction or property read to module initialization. Iris shares other evidence
  locally or leaves it inline. Compare when each field is read, not how many reads appear in each
  file.
- An effect is a zero-argument action function. For recognized canonical `Effect` and
  `Control.Monad.ST.Internal` instances, Iris can combine `pure`, `bind`, `discardUnit`-based
  discard, `map`, and `apply` without calling each combinator. Iris can capture or evaluate operands
  when it builds the action, and runs the action body when the thunk is called. Inspect both moments
  before you call an evaluation-order difference harmless. Iris does not recognize similar
  user-defined monads.

## Modules, control flow, and integrations

- Iris emits each PureScript module as an ES module at `<Module>/index.js`. It imports another module only
  when the generated code references it, so an import that optimization leaves unused does not
  initialize its module. Foreign
  declarations read exports from the adjacent `foreign.js` or `foreign.jsx`. Inlined callers can
  import a foreign constant directly. Iris validates export names, not a foreign value's runtime
  shape or its declared PureScript type.
- Top-level functions can appear apart from the ordered top-level values. A value initializer is a
  direct expression or an immediately invoked function.
- Iris can initialize a cyclic instance dictionary directly when its fields need no values that
  are still unavailable. A superclass thunk, for example, can refer to a dictionary declared later.
  In the [cyclic dictionary fixture](../tests-integration/fixtures/compiler/1787392080_cyclic_instance_dictionaries/output/Main/index.js),
  `applicativeBox` initializes directly, while `seedBox` uses a memoizing binding from `runtime.js`.
  Recursive local non-function values also use memoizing bindings. A strict top-level cycle involving
  a non-instance value produces a diagnostic and an initializer that throws when the module loads.
- Cases and guards become branches and pattern tests. A non-exhaustive match can throw a
  pattern-match error at run time. Tail-recursive functions can become loops or state dispatch. Iris
  can bind intermediate values to keep evaluation order, even when neighboring expressions are
  inlined.
- Recognized `Iris.StyleX` operations can import `@stylexjs/stylex` and call its APIs directly. The
  virtual Iris StyleX modules are not runtime imports. Inspect the actual output and dependencies
  when you review this path.

## Reviewing purs against Iris

The two compilers' representations do not mix. A different `Proxy` shape, or a different point at
which a `Bind` field is read, as in the
[Control.Bind investigation in issue #559](https://github.com/purefunctor/purescript-iris/issues/559),
does not by itself show a compiler bug, and it is not a blanket exemption. Keep each compiler's
output, foreign files, and runtime helpers together.

1. Pin both compiler versions, the dependency set, the source and FFI revisions, the build options,
   and the entry point. Hash both generated files for each corresponding module pair, and the
   relevant foreign files and runtime helpers. Trace callers, imports, producers, and consumers, not
   only the corresponding declarations. Review again when inputs, hashes, or relevant guidance
   change. If a project keeps a list of accepted differences, check each entry's pins and hashes. An
   entry never exempts new output.
2. Classify each module pair and explain how the pair differs in shape, identity, evaluation timing,
   and what a valid program can observe. Foreign code, unsafe coercion, mixed trees, and mutable or
   impure dictionaries need separate treatment, not a plain equivalence claim.

   | Classification | Record with it         |
   | -------------- | ---------------------- |
   | Reviewed       | The scope and evidence |
   | Inconclusive   | The missing evidence   |
   | Unreviewed     | Nothing further        |

3. Before you claim a semantic mismatch, work out a valid PureScript program that tells the
   compilers apart, and the result you expect from each. Run it with each compiler's own output and
   FFI. Keep both generated trees, the results, and any failure logs. Matching results cover only
   the cases you ran. They do not prove equivalence. Do not accept or update goldens to settle a
   difference.

## Where to check these claims

Review generated output first. These tracked outputs are examples, not complete contracts.
Regenerate output for the exact inputs under review.

| Behavior                         | Example output                                                                                                                                                     |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Data constructors                | [1784637780_data_declarations](../tests-integration/fixtures/compiler/1784637780_data_declarations/output/Main/index.js)                                           |
| Newtypes                         | [1787506320_direct_newtype_constructor_application](../tests-integration/fixtures/compiler/1787506320_direct_newtype_constructor_application/output/Main/index.js) |
| Instance dictionaries            | [1787392080_cyclic_instance_dictionaries](../tests-integration/fixtures/compiler/1787392080_cyclic_instance_dictionaries/output/Main/index.js)                     |
| Record updates                   | [1784906340_record_update_expressions](../tests-integration/fixtures/compiler/1784906340_record_update_expressions/output/Main/index.js)                           |
| Boolean and `Int` operations     | [1787547540_known_primitive_operations](../tests-integration/fixtures/compiler/1787547540_known_primitive_operations/output/Main/index.js)                         |
| Comparisons                      | [1792887683_known_primitive_comparisons](../tests-integration/fixtures/compiler/1792887683_known_primitive_comparisons/output/Main/index.js)                       |
| `Number` and `String` operations | [1792887743_known_number_and_string_operations](../tests-integration/fixtures/compiler/1792887743_known_number_and_string_operations/output/Main/index.js)         |
| Effect actions                   | [1787673600_effect_do_thunks](../tests-integration/fixtures/compiler/1787673600_effect_do_thunks/output/Main/index.js)                                             |
| StyleX integration               | [1787994720_stylex_intrinsics](../tests-integration/fixtures/compiler/1787994720_stylex_intrinsics/output/Main/index.js)                                           |

When output is surprising, read the implementation.

| Topic                                        | Source                                                                                          |
| -------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Constructor, literal, and operator emission  | [render/syntax.rs](../compiler-backend/javascript/src/convert/generator/render/syntax.rs)       |
| Newtype lowering                             | [expression.rs](../compiler-backend/functional-convert/src/expression.rs)                       |
| Dictionary creation                          | [declaration.rs](../compiler-backend/functional-convert/src/declaration.rs)                     |
| Evidence sharing                             | [evidence.rs](../compiler-backend/functional-convert/src/evidence.rs)                           |
| Let inlining and literal folding             | [optimize.rs](../compiler-backend/functional/src/optimize.rs)                                   |
| Cross-module inlining                        | [inline.rs](../compiler-backend/functional-optimize/src/inline.rs)                               |
| Normalization by evaluation                  | [normalize.rs](../compiler-backend/functional-optimize/src/normalize.rs)                         |
| Call and primitive operation recognition     | [application.rs](../compiler-backend/functional-convert/src/application.rs)                     |
| Initializers, patterns, effects, and exports | [render.rs](../compiler-backend/javascript/src/convert/generator/render.rs)                     |
| Cycle selection                              | [render/structure.rs](../compiler-backend/javascript/src/convert/generator/render/structure.rs) |
| Record emission                              | [tree.rs](../compiler-backend/javascript/src/tree.rs)                                           |
| StyleX lowering                              | [stylex.rs](../compiler-backend/functional-convert/src/stylex.rs)                               |
| Foreign validation                           | [foreign-javascript/src/lib.rs](../compiler-backend/foreign-javascript/src/lib.rs)              |

For fixtures and golden regeneration, see [CONTRIBUTING.md](../CONTRIBUTING.md).
