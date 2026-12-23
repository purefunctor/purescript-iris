import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Show from "../Data.Show/index.js";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function equation($maybe) {
  return ($int) => {
    if ($int === (0 | 0)) {
      return "zero";
    }
    const value = $maybe;
    if (value === "Nothing") {
      return "nothing";
    }
    if (value.tag === "Just") {
      return "just";
    }
    throw new Error("Pattern match failure");
  };
}
export function branch(count) {
  const $scrutinee = [];
  if (count === (0 | 0)) {
    return "zero";
  }
  const values = $scrutinee;
  if (Array.isArray(values) && values.length === 0) {
    return "empty";
  }
  return "values";
}
export function equationSibling($pair) {
  if ($pair.tag === "Pair") {
    const { _1: value, _2: values } = $pair;
    if (Array.isArray(values) && values.length === 0) {
      return /* @__PURE__ */ showMaybeIntDictShow(value);
    }
    return "values";
  } else {
    throw new Error("Pattern match failure");
  }
}
export function lambdaSibling($pair) {
  if ($pair.tag === "Pair") {
    const { _1: value, _2: values } = $pair;
    if (Array.isArray(values) && values.length === 0) {
      return /* @__PURE__ */ showMaybeIntDictShow(value);
    }
    return "values";
  } else {
    throw new Error("Pattern match failure");
  }
}
const showMaybeIntDict = /* @__PURE__ */ Data_Maybe.showMaybe(Data_Show.showInt);
const showMaybeIntDictShow = /* @__PURE__ */ Data_Show.show(showMaybeIntDict);
export const empty = {
  tag: "Pair",
  _1: "Nothing",
  _2: []
};
export const equations = [equation("Nothing")(0 | 0), equation("Nothing")(1 | 0)];
export const branchSibling = (() => {
  if (empty.tag === "Pair") {
    const { _1: value, _2: values } = empty;
    if (Array.isArray(values) && values.length === 0) {
      return /* @__PURE__ */ showMaybeIntDictShow(value);
    }
    return "values";
  }
  throw new Error("Pattern match failure");
})();
export const letSibling = (() => {
  if (empty.tag === "Pair") {
    const { _1: value, _2: values } = empty;
    if (Array.isArray(values) && values.length === 0) {
      return /* @__PURE__ */ showMaybeIntDictShow(value);
    }
    return "values";
  } else {
    throw new Error("Pattern match failure");
  }
})();
export const whereSibling = (() => {
  if (empty.tag === "Pair") {
    const { _1: value, _2: values } = empty;
    if (Array.isArray(values) && values.length === 0) {
      return /* @__PURE__ */ showMaybeIntDictShow(value);
    }
    return "values";
  } else {
    throw new Error("Pattern match failure");
  }
})();
export const siblings = [
  equationSibling(empty),
  lambdaSibling(empty),
  branchSibling,
  letSibling,
  whereSibling
];
