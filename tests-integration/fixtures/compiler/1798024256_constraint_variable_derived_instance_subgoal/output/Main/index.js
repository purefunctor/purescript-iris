import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
export const Proxy = "Proxy";
export const Dict = ($value0) => ({
  tag: "Dict",
  _1: $value0
});
export const Tagged = ($value0) => ({
  tag: "Tagged",
  _1: $value0
});
export function value(dictionary) {
  return dictionary.value;
}
export function make($proxy) {
  return (inner) => {
    return {
      tag: "Dict",
      _1: (dictionary) => /* @__PURE__ */ inner(dictionary)
    };
  };
}
export function eqDict(dictionary) {
  return { eq: ($dict) => {
    if ($dict.tag === "Dict") {
      const { _1: left } = $dict;
      return ($dict$1) => {
        if ($dict$1.tag === "Dict") {
          const { _1: right } = $dict$1;
          return /* @__PURE__ */ left(dictionary) === /* @__PURE__ */ right(dictionary);
        } else {
          throw new Error("Pattern match failure");
        }
      };
    } else {
      throw new Error("Pattern match failure");
    }
  } };
}
export function ordDict(dictionary) {
  return {
    Eq0: () => /* @__PURE__ */ eqDict(dictionary),
    compare: ($dict) => {
      if ($dict.tag === "Dict") {
        const { _1: left } = $dict;
        return ($dict$1) => {
          if ($dict$1.tag === "Dict") {
            const { _1: right } = $dict$1;
            return /* @__PURE__ */ Data_Ord.compare(Data_Ord.ordInt)(/* @__PURE__ */ left(dictionary))(/* @__PURE__ */ right(dictionary));
          } else {
            throw new Error("Pattern match failure");
          }
        };
      } else {
        throw new Error("Pattern match failure");
      }
    }
  };
}
export function eqTagged(dictionary) {
  return { eq: (left) => {
    return (right) => {
      if (left.tag === "Tagged" && right.tag === "Tagged") {
        const { _1: left0 } = left;
        const { _1: right0 } = right;
        if (/* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ eqDict(dictionary))(left0)(right0)) {
          return true;
        } else {
          return false;
        }
      }
      throw new Error("Pattern match failure");
    };
  } };
}
export function ordTagged(dictionary) {
  return {
    Eq0: () => /* @__PURE__ */ eqTagged(dictionary),
    compare: (left) => {
      return (right) => {
        if (left.tag === "Tagged" && right.tag === "Tagged") {
          const { _1: left0 } = left;
          const { _1: right0 } = right;
          const $scrutinee = /* @__PURE__ */ Data_Ord.compare(/* @__PURE__ */ ordDict(dictionary))(left0)(right0);
          if ($scrutinee === "EQ") {
            return "EQ";
          }
          const ordering = $scrutinee;
          return ordering;
        }
        throw new Error("Pattern match failure");
      };
    }
  };
}
export function eqWrapped(dictionary) {
  return /* @__PURE__ */ eqDict(dictionary);
}
export function eqFromOrd(ordADict) {
  return (left) => (right) => /* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ ordADict.Eq0())(left)(right);
}
export const valueInt = { value: 42 | 0 };
export const dict = make("Proxy")((valueIntDict) => /* @__PURE__ */ value(valueIntDict));
export const fromDerived = /* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ eqTagged(valueInt))({
  tag: "Tagged",
  _1: dict
})({
  tag: "Tagged",
  _1: dict
});
export const fromSuperclass = /* @__PURE__ */ eqFromOrd(/* @__PURE__ */ ordTagged(valueInt))({
  tag: "Tagged",
  _1: dict
})({
  tag: "Tagged",
  _1: dict
});
export const fromNewtype = /* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ eqWrapped(valueInt))(dict)(dict);
