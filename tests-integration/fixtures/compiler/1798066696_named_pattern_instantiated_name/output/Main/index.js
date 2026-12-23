import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Tuple from "../Data.Tuple/index.js";
export function equation(pair) {
  if (pair.tag === "Tuple") {
    const { _1: items } = pair;
    return /* @__PURE__ */ showArrayIntDictShow([...items, 1 | 0]) + /* @__PURE__ */ showTupleArrayIntIntDictShow(pair);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function lambda(pair) {
  if (pair.tag === "Tuple") {
    const { _1: items } = pair;
    return /* @__PURE__ */ showArrayIntDictShow([...items, 1 | 0]) + /* @__PURE__ */ showTupleArrayIntIntDictShow(pair);
  } else {
    throw new Error("Pattern match failure");
  }
}
const showArrayIntDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showInt);
const showArrayIntDictShow = /* @__PURE__ */ Data_Show.show(showArrayIntDict);
const showTupleArrayIntIntDict = /* @__PURE__ */ Data_Tuple.showTuple(showArrayIntDict)(Data_Show.showInt);
const showTupleArrayIntIntDictShow = /* @__PURE__ */ Data_Show.show(showTupleArrayIntIntDict);
export const none = [];
export const constructor = /* @__PURE__ */ (() => {
  if ("Nothing".tag === "Just") {
    const whole = "Nothing";
    const { _1: value } = "Nothing";
    return /* @__PURE__ */ Data_Show.show(Data_Show.showInt)(value + (1 | 0) | 0) + /* @__PURE__ */ Data_Show.show(/* @__PURE__ */ Data_Maybe.showMaybe(Data_Show.showInt))(whole);
  }
  return "none";
})();
export const annotation = /* @__PURE__ */ (() => {
  const items = none;
  const numbers = none;
  return /* @__PURE__ */ showArrayIntDictShow(items) + /* @__PURE__ */ showArrayIntDictShow(numbers);
})();
export const binding = /* @__PURE__ */ (() => {
  const items = none;
  const numbers = none;
  return /* @__PURE__ */ showArrayIntDictShow(items) + /* @__PURE__ */ showArrayIntDictShow(numbers);
})();
export const results = [
  constructor,
  annotation,
  equation({
    tag: "Tuple",
    _1: [],
    _2: 2 | 0
  }),
  lambda({
    tag: "Tuple",
    _1: [],
    _2: 2 | 0
  }),
  binding
];
