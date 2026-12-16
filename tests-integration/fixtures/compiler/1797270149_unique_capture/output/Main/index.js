import * as Iris_Unique from "../Iris.Unique/index.js";
import * as $runtime from "../runtime.js";
export function forward(uniqueADict) {
  return {
    left: /* @__PURE__ */ Iris_Unique.unique(uniqueADict),
    right: /* @__PURE__ */ Iris_Unique.unique(uniqueADict)
  };
}
export function readKey(get) {
  return get;
}
export const pair = /* @__PURE__ */ forward(/* @__PURE__ */ $runtime.unique());
export const local = /* @__PURE__ */ (() => {
  const uniqueIntDict = /* @__PURE__ */ $runtime.unique();
  return {
    left: /* @__PURE__ */ Iris_Unique.unique(uniqueIntDict),
    right: /* @__PURE__ */ Iris_Unique.unique(uniqueIntDict)
  };
})();
export const holder = /* @__PURE__ */ (() => {
  const uniqueIntDict = /* @__PURE__ */ $runtime.unique();
  return ($int) => /* @__PURE__ */ Iris_Unique.unique(uniqueIntDict);
})();
