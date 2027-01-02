import * as $runtime from "../runtime.js";
export const Nothing = "Nothing";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export function eqMaybe(eqADict) {
  return { eq: (left) => {
    return (right) => {
      if (left === "Nothing" && right === "Nothing") {
        return true;
      }
      if (left.tag === "Just" && right.tag === "Just") {
        return eqADict.eq(left._1)(right._1);
      }
      return false;
    };
  } };
}
export function ordMaybe(ordADict) {
  return {
    Eq0: () => eqMaybe(ordADict.Eq0()),
    compare: (left) => {
      return (right) => {
        if (left === "Nothing" && right === "Nothing") {
          return "EQ";
        }
        if (left === "Nothing") {
          return "LT";
        }
        if (right === "Nothing") {
          return "GT";
        }
        if (left.tag === "Just" && right.tag === "Just") {
          return ordADict.compare(left._1)(right._1);
        }
        throw $runtime.patternFailure();
      };
    }
  };
}
