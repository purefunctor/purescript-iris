import * as Safe_Coerce from "../Safe.Coerce/index.js";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export const Apply = ($value0) => ({
  tag: "Apply",
  _1: $value0
});
export const accepted = /* @__PURE__ */ Safe_Coerce.coerce({});
