import * as $runtime from "../runtime.js";
export const Left = ($value0) => ({
  tag: "Left",
  _1: $value0
});
export const Right = ($value0) => ({
  tag: "Right",
  _1: $value0
});
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export const Const2 = ($value0) => ({
  tag: "Const2",
  _1: $value0
});
export const bifunctorEither = /* @__PURE__ */ (() => {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "Left") {
          return {
            tag: "Left",
            _1: firstFunction(value._1)
          };
        }
        if (value.tag === "Right") {
          return {
            tag: "Right",
            _1: secondFunction(value._1)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
export const bifunctorPair = /* @__PURE__ */ (() => {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "Pair") {
          return {
            tag: "Pair",
            _1: firstFunction(value._1),
            _2: secondFunction(value._2)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
export const bifunctorConst2TypeType = /* @__PURE__ */ (() => {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "Const2") {
          return {
            tag: "Const2",
            _1: value._1
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
