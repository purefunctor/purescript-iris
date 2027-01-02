import * as $runtime from "../runtime.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Newtype from "../Data.Newtype/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
import * as Library from "../Library/index.js";
import { showArrayImpl as Data_Show_showArrayImpl, showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export const Label = "Label";
export function sequence(action) {
  return (emit) => {
    return () => {
      const value = action();
      return Library.ignore(Effect.functorEffect)(emit(value + (1 | 0) | 0))();
    };
  };
}
export function matches(x) {
  return (y) => {
    return (z) => {
      return x === y && y === z;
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
          Data_Ord.compare(Data_Ord.ordInt)(x)(x),
          Data_Ord.compare(Data_Ord.ordNumber)(y)(1.5),
          Data_Ord.compare(Data_Ord.ordString)(s)(t)
        ];
      };
    };
  };
}
export function rendered(xs) {
  return Data_Show.show(showArrayIntDict)(Data_Semigroup.append(Data_Semigroup.semigroupArray)(xs)(xs)) + (Data_Show.show(showArrayIntDict)(xs) + Data_Show_showArrayImpl(Data_Show.show(showArrayIntDict))([xs]));
}
export function unwrapped(newtypeTIntDict) {
  return (t) => {
    const t$1 = Data_Newtype.unwrap(newtypeTIntDict)(t);
    return Data_Newtype.unwrap(newtypeTIntDict)(t$1);
  };
}
export function tagged(taggedADict) {
  return (x) => Library.tag(taggedADict)(Library.useless(taggedADict)(x));
}
export function concrete(n) {
  return {
    tag: "Tuple",
    _1: n,
    _2: "label"
  };
}
export function directed(showADict) {
  return (x) => (xs) => ({
    tag: "Tuple",
    _1: Data_Show_showArrayImpl(Data_Show.show(showADict))([x]),
    _2: Data_Semigroup.append(Data_Semigroup.semigroupArray)(xs)(Library.emptyAlways(Data_Monoid.monoidArray))
  });
}
const showArrayIntDict = { show: /* @__PURE__ */ Data_Show_showArrayImpl(Data_Show_showIntImpl) };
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
