import * as Data_Generic_Rep from "../Data.Generic.Rep/index.js";
import * as Unsafe_Coerce from "../Unsafe.Coerce/index.js";
import * as $runtime from "../runtime.js";
export const Phantom = ($value0) => ({
  tag: "Phantom",
  _1: $value0
});
export function roundtrip(value) {
  return /* @__PURE__ */ Data_Generic_Rep.to(genericPhantomConstructorArgumentInt)(/* @__PURE__ */ Data_Generic_Rep.from(genericPhantomConstructorArgumentInt)(value));
}
export const genericPhantomConstructorArgumentInt = /* @__PURE__ */ (() => {
  return {
    to: (representation) => ({
      tag: "Phantom",
      _1: representation
    }),
    from: (value) => {
      if (value.tag === "Phantom") {
        const { _1: field0 } = value;
        return field0;
      }
      $runtime.fail();
    }
  };
})();
export const newtypeTagged = { Coercible0: () => ({}) };
export const genericTaggedConstructorArgument = {
  to: (representation) => representation,
  from: (value) => value
};
export const result = /* @__PURE__ */ Unsafe_Coerce.unsafeCoerce(42 | 0);
export const observed = 37 | 0;
