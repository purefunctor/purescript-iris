import * as Iris_Unique from "../Iris.Unique/index.js";
import * as $runtime from "../runtime.js";
export function node(uniqueIntDict) {
  return (other) => ({
    key: /* @__PURE__ */ Iris_Unique.unique(uniqueIntDict),
    other
  });
}
export const left = /* @__PURE__ */ node(/* @__PURE__ */ $runtime.unique())(($int) => right.key);
export const right = /* @__PURE__ */ node(/* @__PURE__ */ $runtime.unique())(($int) => left.key);
