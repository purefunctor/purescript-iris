import * as $runtime from "../runtime.js";
import "../Data.Functor/index.js";
import * as Data_Functor_Contravariant from "../Data.Functor.Contravariant/index.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Predicate = ($value0) => ({
  tag: "Predicate",
  _1: $value0
});
export const BoxedInput = ($value0) => ({
  tag: "BoxedInput",
  _1: $value0
});
export const functorBox = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (value) => {
      if (value.tag === "Box") {
        return {
          tag: "Box",
          _1: $function(value._1)
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const contravariantPredicate = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "Predicate") {
        const { _1: field0 } = value;
        return {
          tag: "Predicate",
          _1: (argument) => field0($function(argument))
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const contravariantBoxedInput = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "BoxedInput") {
        return {
          tag: "BoxedInput",
          _1: Data_Functor_Contravariant.cmap(contravariantPredicate)((element) => {
            if (element.tag === "Box") {
              return {
                tag: "Box",
                _1: $function(element._1)
              };
            }
            throw $runtime.patternFailure();
          })(value._1)
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
