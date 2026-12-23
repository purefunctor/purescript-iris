import * as Data_Show from "../Data.Show/index.js";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function equation($pair) {
  if ($pair.tag === "Pair") {
    const { _1: items, _2: count } = $pair;
    const empty = items;
    return /* @__PURE__ */ showArrayIntDictShow([...empty, count]) + /* @__PURE__ */ showArrayStringDictShow([...empty, "text"]);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function named(whole) {
  if (whole.tag === "Pair") {
    const { _1: items } = whole;
    const empty = items;
    return /* @__PURE__ */ showArrayIntDictShow([...empty, (($pair) => {
      if ($pair.tag === "Pair") {
        const { _2: value } = $pair;
        return value;
      } else {
        throw new Error("Pattern match failure");
      }
    })(whole)]) + /* @__PURE__ */ showArrayStringDictShow([...empty, "text"]);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function record($record) {
  const items = $record.items;
  const empty = items;
  return /* @__PURE__ */ showArrayIntDictShow([...empty, 1 | 0]) + /* @__PURE__ */ showArrayStringDictShow([...empty, "text"]);
}
export function lambda(items) {
  const empty = items;
  return /* @__PURE__ */ showArrayIntDictShow([...empty, 1 | 0]) + /* @__PURE__ */ showArrayStringDictShow([...empty, "text"]);
}
const showArrayIntDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showInt);
const showArrayStringDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showString);
const showArrayIntDictShow = /* @__PURE__ */ Data_Show.show(showArrayIntDict);
const showArrayStringDictShow = /* @__PURE__ */ Data_Show.show(showArrayStringDict);
export const none = [];
export const guard = (() => {
  const items = none;
  const empty = items;
  return /* @__PURE__ */ showArrayIntDictShow([...empty, 1 | 0]) + /* @__PURE__ */ showArrayStringDictShow([...empty, "text"]);
  if (true) {
    return "other";
  }
  throw new Error("Pattern match failure");
})();
export const results = [
  equation({
    tag: "Pair",
    _1: [],
    _2: 1 | 0
  }),
  named({
    tag: "Pair",
    _1: [],
    _2: 1 | 0
  }),
  record({ items: [] }),
  lambda([]),
  guard
];
