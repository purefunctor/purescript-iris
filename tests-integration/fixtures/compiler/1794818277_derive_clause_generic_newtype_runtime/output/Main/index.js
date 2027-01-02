import * as $runtime from "../runtime.js";
import "../Data.Generic.Rep/index.js";
import "../Data.Newtype/index.js";
export const Phantom = ($value0) => ({
  tag: "Phantom",
  _1: $value0
});
export function roundtrip(value) {
  if (value.tag === "Phantom") {
    return {
      tag: "Phantom",
      _1: value._1
    };
  }
  throw $runtime.patternFailure();
}
export const genericPhantomConstructorArgumentInt = /* @__PURE__ */ (() => {
  return {
    to: (representation) => ({
      tag: "Phantom",
      _1: representation
    }),
    from: (value) => {
      if (value.tag === "Phantom") {
        return value._1;
      }
      throw $runtime.patternFailure();
    }
  };
})();
export const newtypeTagged = { Coercible0: () => ({}) };
export const genericTaggedConstructorArgument = {
  to: (representation) => representation,
  from: (value) => value
};
export const result = 42 | 0;
export const observed = 37 | 0;
