import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Show from "../Data.Show/index.js";
export function casePattern(value) {
  if (value === (0 | 0)) {
    const first = "Nothing";
    return /* @__PURE__ */ showMaybeIntDictShow(first);
  }
  const second = "Nothing";
  return /* @__PURE__ */ showMaybeIntDictShow(second);
}
export function equation($maybe) {
  return ($int) => {
    if ($int === (0 | 0)) {
      const first = $maybe;
      return /* @__PURE__ */ showMaybeIntDictShow(first);
    }
    const second = $maybe;
    return /* @__PURE__ */ showMaybeIntDictShow(second);
  };
}
export function wildcard(value) {
  if (value === (0 | 0)) {
    const first = "Nothing";
    return /* @__PURE__ */ showMaybeIntDictShow(first);
  }
  const second = "Nothing";
  return /* @__PURE__ */ showMaybeIntDictShow(second);
}
const showMaybeIntDict = /* @__PURE__ */ Data_Maybe.showMaybe(Data_Show.showInt);
const showMaybeIntDictShow = /* @__PURE__ */ Data_Show.show(showMaybeIntDict);
