import * as $runtime from "../runtime.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
import * as Library from "../Library/index.js";
export const Label = "Label";
export function sequence(action) {
  return (emit) => {
    return Library.step(Effect.bindEffect)(action)((value) => Library.ignore(Effect.functorEffect)(emit(value + (1 | 0) | 0)));
  };
}
export function matches(x) {
  return (y) => {
    return (z) => {
      return Library.same(Data_Eq.eqInt)(x)(y) && Library.same(Data_Eq.eqInt)(y)(z);
    };
  };
}
export function flag(value) {
  return Library.describe(Data_Show.showBoolean)(value) + Library.describe(Data_Show.showBoolean)(!value);
}
export function records(left) {
  return (right) => {
    return Library.order(Data_Ord.ordRecord({})(Data_Ord.ordRecordCons(Data_Ord.ordRecordNil)({})({ reflectSymbol: ($proxy) => "value" })(Data_Ord.ordInt)))(left)(right);
  };
}
export function ordered(x) {
  return (y) => {
    return (s) => {
      return (t) => {
        return [
          Library.compared(Data_Ord.ordInt)(x)(x),
          Library.compared(Data_Ord.ordNumber)(y)(1.5),
          Library.compared(Data_Ord.ordString)(s)(t)
        ];
      };
    };
  };
}
export function rendered(xs) {
  return Library.shown(showArrayIntDict)(Library.joined(Data_Semigroup.semigroupArray)(xs)(xs)) + (Library.shownEta(showArrayIntDict)(xs) + Library.shownEta(Data_Show.showArray(showArrayIntDict))([xs]));
}
export function unwrapped(newtypeTIntDict) {
  return (t) => Library.unEta(newtypeTIntDict)(Library.round(newtypeTIntDict)(t));
}
export function tagged(taggedADict) {
  return (x) => Library.tag(taggedADict)(Library.useless(taggedADict)(x));
}
export function concrete(n) {
  return {
    tag: "Tuple",
    _1: unwrapped(newtypeAgeInt)(n),
    _2: tagged(taggedLabel)("Label")
  };
}
export function directed(showADict) {
  return (x) => (xs) => ({
    tag: "Tuple",
    _1: Library.shownAlways(Data_Show.showArray(showADict))([x]),
    _2: Library.joinedAlways(Data_Semigroup.semigroupArray)(xs)(Library.emptyAlways(Data_Monoid.monoidArray))
  });
}
const showArrayIntDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showInt);
export const newtypeAgeInt = { Coercible0: () => ({}) };
export const markerTypeLabel = {};
export const taggedLabel = /* @__PURE__ */ (() => {
  return {
    Marker0: () => markerTypeLabel,
    tag: ($label) => {
      if ($label === "Label") {
        return "label";
      } else {
        throw $runtime.patternFailure();
      }
    }
  };
})();
