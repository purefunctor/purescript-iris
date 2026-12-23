import * as Data_Show from "../Data.Show/index.js";
export function specific($array) {
  if (Array.isArray($array) && $array.length === 0) {
    const items = $array;
    return /* @__PURE__ */ showArrayIntDictShow([...items, 1 | 0]);
  }
  return "other";
}
export function annotated($array) {
  if (Array.isArray($array) && $array.length === 0) {
    const items = $array;
    const empty = items;
    return /* @__PURE__ */ showArrayIntDictShow([...empty, 1 | 0]);
  }
  return "other";
}
const showArrayIntDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showInt);
const showArrayIntDictShow = /* @__PURE__ */ Data_Show.show(showArrayIntDict);
export const none = [];
export const repeated = (() => {
  if (Array.isArray(none) && none.length === 0) {
    const items = none;
    const $left = /* @__PURE__ */ showArrayIntDictShow([...items, 1 | 0]);
    let $result;
    $case: {
      const empty = items;
      $result = /* @__PURE__ */ Data_Show.show(/* @__PURE__ */ Data_Show.showArray(Data_Show.showString))([...empty, "text"]);
      break $case;
    }
    return $left + $result;
  }
  if (true) {
    return "other";
  }
  throw new Error("Pattern match failure");
})();
export const results = [
  specific([]),
  annotated([]),
  repeated
];
