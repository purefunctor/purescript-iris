import * as Safe_Coerce from "../Safe.Coerce/index.js";
export const Explicit = ($value0) => ({
  tag: "Explicit",
  _1: $value0
});
export const SameKind = "SameKind";
export const Inferred = ($value0) => ({
  tag: "Inferred",
  _1: $value0
});
export const explicit = /* @__PURE__ */ Safe_Coerce.coerce({});
export const inferred = /* @__PURE__ */ Safe_Coerce.coerce({});
export const sameKind = /* @__PURE__ */ Safe_Coerce.coerce({});
