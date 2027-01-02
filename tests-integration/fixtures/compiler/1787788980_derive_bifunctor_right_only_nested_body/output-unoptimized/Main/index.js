import * as $runtime from "../runtime.js";
import * as Data_Bifunctor from "../Data.Bifunctor/index.js";
export const RightOnly = ($value0) => ({
  tag: "RightOnly",
  _1: $value0
});
export const NestedRightOnly = ($value0) => ({
  tag: "NestedRightOnly",
  _1: $value0
});
export const bifunctorRightOnlyType = /* @__PURE__ */ (() => {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "RightOnly") {
          return {
            tag: "RightOnly",
            _1: secondFunction(value._1)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
export const bifunctorNestedRightOnlyType = /* @__PURE__ */ (() => {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "NestedRightOnly") {
          return {
            tag: "NestedRightOnly",
            _1: Data_Bifunctor.bimap(bifunctorRightOnlyType)((unchanged) => unchanged)((element) => secondFunction(element))(value._1)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
