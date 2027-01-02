import * as $runtime from "../runtime.js";
export const Chosen = ($value0) => ({
  tag: "Chosen",
  _1: $value0
});
export const Other = "Other";
export function test(partialDict) {
  return [((partialDict$1) => {
    return ($choice) => {
      if ($choice.tag === "Chosen") {
        return $choice._1;
      } else {
        throw $runtime.patternFailure();
      }
    };
  })(partialDict), ((partialDict$2) => {
    return ($choice$1) => {
      if ($choice$1.tag === "Chosen") {
        return 23 | 0;
      } else {
        throw $runtime.patternFailure();
      }
    };
  })(partialDict)];
}
function test_(partialDict) {
  return [($choice) => {
    if ($choice.tag === "Chosen") {
      return $choice._1;
    } else {
      throw $runtime.patternFailure();
    }
  }, ($choice$1) => {
    if ($choice$1.tag === "Chosen") {
      return 23 | 0;
    } else {
      throw $runtime.patternFailure();
    }
  }];
}
export function extract(dictionary) {
  return dictionary.extract;
}
export function test2(partialDict) {
  return [extract(extractChoice), ((partialDict$1) => {
    return ($choice) => {
      if ($choice.tag === "Chosen") {
        return 29 | 0;
      } else {
        throw $runtime.patternFailure();
      }
    };
  })(partialDict)];
}
export const extractChoice = /* @__PURE__ */ (() => {
  return { extract: ($choice) => {
    if ($choice.tag === "Chosen") {
      return $choice._1;
    }
    if ($choice === "Other") {
      return 41 | 0;
    }
    throw $runtime.patternFailure();
  } };
})();
export { test_ as "test'" };
