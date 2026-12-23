import * as Data_Functor from "../Data.Functor/index.js";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function functorPairType(functorFDict) {
  return { map: ($function) => {
    return (value) => {
      if (value.tag === "Pair") {
        const { _1: field0, _2: field1 } = value;
        return {
          tag: "Pair",
          _1: field0,
          _2: /* @__PURE__ */ Data_Functor.map(functorFDict)((element) => $function(element))(field1)
        };
      }
      throw new Error("Pattern match failure");
    };
  } };
}
