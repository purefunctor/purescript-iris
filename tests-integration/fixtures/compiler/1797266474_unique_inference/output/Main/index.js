import * as Iris_Unique from "../Iris.Unique/index.js";
import * as $runtime from "../runtime.js";
export function chained(uniqueCDict) {
  return (secondBCDict) => {
    return (firstABDict) => {
      return ($proxy) => /* @__PURE__ */ Iris_Unique.unique(uniqueCDict);
    };
  };
}
export const firstTypeTypeIntString = {};
export const secondTypeTypeStringBoolean = {};
export const key = /* @__PURE__ */ chained(/* @__PURE__ */ $runtime.unique())(secondTypeTypeStringBoolean)(firstTypeTypeIntString)("Proxy");
