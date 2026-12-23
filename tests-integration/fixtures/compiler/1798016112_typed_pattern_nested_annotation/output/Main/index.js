import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function constructor($pair) {
  if ($pair.tag === "Pair") {
    const { _1: items, _2: count } = $pair;
    return /* @__PURE__ */ showArrayIntDictShow([...items, count]) + /* @__PURE__ */ showArrayStringDictShow([...items, "text"]);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function operator($pair) {
  if ($pair.tag === "Pair") {
    const { _1: items, _2: count } = $pair;
    return /* @__PURE__ */ showArrayIntDictShow([...items, count]) + /* @__PURE__ */ showArrayStringDictShow([...items, "text"]);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function record($record) {
  const count = $record.count;
  const items = $record.items;
  return /* @__PURE__ */ showArrayIntDictShow([...items, count]) + /* @__PURE__ */ showArrayStringDictShow([...items, "text"]);
}
export function array($array) {
  if (Array.isArray($array) && $array.length === 2 && $array[0].tag === "Pair" && $array[0]._1 === "Nothing" && $array[1].tag === "Pair") {
    const { _2: count } = $array[1];
    return count;
  }
  return 0 | 0;
}
export function lambda($record) {
  const count = $record.count;
  const items = $record.items;
  return /* @__PURE__ */ showArrayIntDictShow([...items, count]) + /* @__PURE__ */ showArrayStringDictShow([...items, "text"]);
}
export function laterEquation($pair) {
  return ($int) => {
    if ($pair.tag === "Pair" && $int === (0 | 0)) {
      const { _2: count } = $pair;
      return count;
    }
    if ($pair.tag === "Pair") {
      const value = $int;
      return value;
    }
    throw new Error("Pattern match failure");
  };
}
export function describe(dictionary) {
  return dictionary.describe;
}
const showArrayIntDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showInt);
const showArrayStringDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showString);
const showArrayIntDictShow = /* @__PURE__ */ Data_Show.show(showArrayIntDict);
const showArrayStringDictShow = /* @__PURE__ */ Data_Show.show(showArrayStringDict);
export const describeUnit = /* @__PURE__ */ (() => {
  return { describe: ($unit) => {
    return ($pair) => {
      if ($pair.tag === "Pair") {
        const { _1: items, _2: count } = $pair;
        return /* @__PURE__ */ showArrayIntDictShow([...items, count]) + /* @__PURE__ */ showArrayStringDictShow([...items, "text"]);
      } else {
        throw new Error("Pattern match failure");
      }
    };
  } };
})();
export const results = [
  constructor({
    tag: "Pair",
    _1: [],
    _2: 5 | 0
  }),
  operator({
    tag: "Pair",
    _1: [],
    _2: 5 | 0
  }),
  record({
    items: [],
    count: 5 | 0
  }),
  lambda({
    items: [],
    count: 5 | 0
  }),
  /* @__PURE__ */ describe(describeUnit)(Data_Unit.unit)({
    tag: "Pair",
    _1: [],
    _2: 5 | 0
  })
];
export const counts = [
  array([{
    tag: "Pair",
    _1: "Nothing",
    _2: 4 | 0
  }, {
    tag: "Pair",
    _1: "Nothing",
    _2: 5 | 0
  }]),
  laterEquation({
    tag: "Pair",
    _1: "Nothing",
    _2: 5 | 0
  })(0 | 0),
  laterEquation({
    tag: "Pair",
    _1: "Nothing",
    _2: 5 | 0
  })(1 | 0)
];
