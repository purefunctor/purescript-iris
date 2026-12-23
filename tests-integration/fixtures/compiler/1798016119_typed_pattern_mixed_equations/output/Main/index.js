import * as Data_Show from "../Data.Show/index.js";
export function annotatedFirst($array) {
  return ($int) => {
    if ($int === (0 | 0)) {
      const items = $array;
      return /* @__PURE__ */ showArrayIntDictShow([...items, 1 | 0]);
    }
    const rest = $array;
    const items$1 = rest;
    return /* @__PURE__ */ showArrayIntDictShow([...items$1, 1 | 0]) + /* @__PURE__ */ showArrayStringDictShow([...items$1, "text"]);
  };
}
export function annotatedLast($array) {
  return ($int) => {
    if ($int === (0 | 0)) {
      const rest = $array;
      const items = rest;
      return /* @__PURE__ */ showArrayIntDictShow([...items, 1 | 0]) + /* @__PURE__ */ showArrayStringDictShow([...items, "text"]);
    }
    const items$1 = $array;
    return /* @__PURE__ */ showArrayIntDictShow([...items$1, 1 | 0]);
  };
}
const showArrayIntDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showInt);
const showArrayStringDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showString);
const showArrayIntDictShow = /* @__PURE__ */ Data_Show.show(showArrayIntDict);
const showArrayStringDictShow = /* @__PURE__ */ Data_Show.show(showArrayStringDict);
export const results = [
  annotatedFirst([])(0 | 0),
  annotatedFirst([])(1 | 0),
  annotatedLast([])(1 | 0),
  annotatedLast([])(0 | 0)
];
