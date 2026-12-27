import * as Data_Either from "../Data.Either/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Function from "../Data.Function/index.js";
import * as Data_Lens_Internal_Market from "../Data.Lens.Internal.Market/index.js";
import * as Data_Lens_Prism from "../Data.Lens.Prism/index.js";
import * as Data_Lens_Prism_Maybe from "../Data.Lens.Prism.Maybe/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Traversable from "../Data.Traversable/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
function $Just($value0) {
  return {
    tag: "Just",
    _1: $value0
  };
}
function $Left($value0) {
  return {
    tag: "Left",
    _1: $value0
  };
}
function $Right($value0) {
  return {
    tag: "Right",
    _1: $value0
  };
}
export function test(choicePDict) {
  return /* @__PURE__ */ Data_Lens_Prism.prism(Data_Maybe.Just)(Data_Maybe.maybe(/* @__PURE__ */ $Left("Nothing"))(Data_Either.Right))(choicePDict);
}
function test_(choicePDict) {
  return /* @__PURE__ */ Data_Lens_Prism.prism(Data_Maybe.Just)(Data_Maybe.maybe(/* @__PURE__ */ $Left("Nothing"))(Data_Either.Right))(choicePDict);
}
export function test2(choicePDict) {
  return /* @__PURE__ */ Data_Lens_Prism.prism(Data_Function.const("Nothing"))(Data_Maybe.maybe(/* @__PURE__ */ $Right(Data_Unit.unit))(Data_Function.const(/* @__PURE__ */ $Left("Nothing"))))(choicePDict);
}
const eqMaybeEqIntDict = /* @__PURE__ */ Data_Maybe.eqMaybe(Data_Eq.eqInt);
const eqArrayEqIntDict = /* @__PURE__ */ Data_Eq.eqArray(Data_Eq.eqInt);
const eqArrayEqMaybeEqIntDict = /* @__PURE__ */ Data_Eq.eqArray(eqMaybeEqIntDict);
const eqEitherMaybeIntUnitDict = /* @__PURE__ */ Data_Either.eqEither(eqMaybeEqIntDict)(Data_Eq.eqUnit);
const eqEitherArrayMaybeIntDict = /* @__PURE__ */ Data_Either.eqEither(eqArrayEqMaybeEqIntDict)(eqArrayEqIntDict);
const eqEitherMaybeIntUnitDictEq = /* @__PURE__ */ Data_Eq.eq(eqEitherMaybeIntUnitDict);
const eqEitherArrayMaybeIntDictEq = /* @__PURE__ */ Data_Eq.eq(eqEitherArrayMaybeIntDict);
const $specialized7 = /* @__PURE__ */ Data_Lens_Prism.below(Data_Traversable.traversableArray);
export const results = [
  /* @__PURE__ */ eqEitherArrayMaybeIntDictEq(Data_Lens_Prism.matching(/* @__PURE__ */ $specialized7(/* @__PURE__ */ test(Data_Lens_Internal_Market.choiceMarket))(Data_Lens_Internal_Market.choiceMarket))([/* @__PURE__ */ $Just(3 | 0), /* @__PURE__ */ $Just(8 | 0)]))(/* @__PURE__ */ $Right([3 | 0, 8 | 0])),
  /* @__PURE__ */ eqEitherArrayMaybeIntDictEq(Data_Lens_Prism.matching(/* @__PURE__ */ $specialized7(/* @__PURE__ */ test_(Data_Lens_Internal_Market.choiceMarket))(Data_Lens_Internal_Market.choiceMarket))([/* @__PURE__ */ $Just(3 | 0), /* @__PURE__ */ $Just(8 | 0)]))(/* @__PURE__ */ $Right([3 | 0, 8 | 0])),
  /* @__PURE__ */ eqEitherArrayMaybeIntDictEq(Data_Lens_Prism.matching(/* @__PURE__ */ $specialized7(/* @__PURE__ */ Data_Lens_Prism_Maybe._Just(Data_Lens_Internal_Market.choiceMarket))(Data_Lens_Internal_Market.choiceMarket))([/* @__PURE__ */ $Just(3 | 0), /* @__PURE__ */ $Just(8 | 0)]))(/* @__PURE__ */ $Right([3 | 0, 8 | 0])),
  /* @__PURE__ */ eqEitherArrayMaybeIntDictEq(Data_Lens_Prism.matching(/* @__PURE__ */ $specialized7(/* @__PURE__ */ test(Data_Lens_Internal_Market.choiceMarket))(Data_Lens_Internal_Market.choiceMarket))([/* @__PURE__ */ $Just(3 | 0), "Nothing"]))(/* @__PURE__ */ $Left([/* @__PURE__ */ $Just(3 | 0), "Nothing"])),
  /* @__PURE__ */ eqEitherMaybeIntUnitDictEq(Data_Lens_Prism.matching(/* @__PURE__ */ test2(Data_Lens_Internal_Market.choiceMarket))("Nothing"))(/* @__PURE__ */ $Right(Data_Unit.unit)),
  /* @__PURE__ */ eqEitherMaybeIntUnitDictEq(Data_Lens_Prism.matching(/* @__PURE__ */ test2(Data_Lens_Internal_Market.choiceMarket))(/* @__PURE__ */ $Just(8 | 0)))(/* @__PURE__ */ $Left("Nothing")),
  /* @__PURE__ */ eqEitherMaybeIntUnitDictEq(Data_Lens_Prism.matching(/* @__PURE__ */ Data_Lens_Prism_Maybe._Nothing(Data_Lens_Internal_Market.choiceMarket))("Nothing"))(/* @__PURE__ */ $Right(Data_Unit.unit))
];
export { test_ as "test'" };
