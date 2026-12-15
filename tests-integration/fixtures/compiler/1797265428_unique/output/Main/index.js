import * as Iris_Unique from "../Iris.Unique/index.js";
import * as Keys from "../Keys/index.js";
import * as $runtime from "../runtime.js";
export const first = /* @__PURE__ */ Iris_Unique.unique(/* @__PURE__ */ $runtime.unique());
export const exported = Keys.first;
export const keys = {
  first,
  alias: Keys.first,
  other: Keys.second,
  exported
};
