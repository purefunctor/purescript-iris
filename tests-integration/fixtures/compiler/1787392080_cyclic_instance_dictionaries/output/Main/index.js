import * as $runtime from "../runtime.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function liftApplicative(applicativeFunctorDict) {
  return ($function) => (value) => /* @__PURE__ */ Control_Apply.apply(/* @__PURE__ */ applicativeFunctorDict.Apply0())(/* @__PURE__ */ Control_Applicative.pure(applicativeFunctorDict)($function))(value);
}
export function applyMonad(monadMonadDict) {
  return (functions) => (values) => /* @__PURE__ */ Control_Bind.bind(/* @__PURE__ */ monadMonadDict.Bind1())(functions)(($function) => /* @__PURE__ */ Control_Bind.bind(/* @__PURE__ */ monadMonadDict.Bind1())(values)((value) => /* @__PURE__ */ Control_Applicative.pure(/* @__PURE__ */ monadMonadDict.Applicative0())($function(value))));
}
export function seed(dictionary) {
  return dictionary.seed;
}
export function step(dictionary) {
  return dictionary.step;
}
export function check(dictionary) {
  return dictionary.check;
}
export function use(n) {
  if (n === (0 | 0)) {
    return 1 | 0;
  }
  return /* @__PURE__ */ check(testInt)(n);
}
const $lazy_seedBox = $runtime.binding("seedBox", () => {
  return { seed: /* @__PURE__ */ step(stepBox)({
    tag: "Box",
    _1: result
  }) };
});
export const applicativeBox = {
  Apply0: () => applyBox,
  pure: Box
};
export const functorBox = { map: /* @__PURE__ */ liftApplicative(applicativeBox) };
export const monadBox = {
  Applicative0: () => applicativeBox,
  Bind1: () => bindBox
};
export const applyBox = {
  Functor0: () => functorBox,
  apply: /* @__PURE__ */ applyMonad(monadBox)
};
export const bindBox = /* @__PURE__ */ (() => {
  return {
    Apply0: () => applyBox,
    bind: ($box) => {
      if ($box.tag === "Box") {
        const { _1: value } = $box;
        return (continuation) => {
          return continuation(value);
        };
      } else {
        throw $runtime.patternFailure();
      }
    }
  };
})();
export const result = (() => {
  const $scrutinee = /* @__PURE__ */ Data_Functor.map(functorBox)((value) => value)({
    tag: "Box",
    _1: 42 | 0
  });
  if ($scrutinee.tag === "Box") {
    const { _1: value$1 } = $scrutinee;
    return value$1;
  }
  throw $runtime.patternFailure();
})();
export const stepBox = /* @__PURE__ */ (() => {
  return {
    Seed0: () => $lazy_seedBox(),
    step: ($box) => {
      if ($box.tag === "Box" && $box._1 === (0 | 0)) {
        return /* @__PURE__ */ seed($lazy_seedBox());
      }
      if ($box.tag === "Box") {
        return {
          tag: "Box",
          _1: 7 | 0
        };
      }
      throw $runtime.patternFailure();
    }
  };
})();
export const seedBox = $lazy_seedBox();
export const testInt = /* @__PURE__ */ (() => {
  return { check: ($int) => {
    if ($int === (0 | 0)) {
      return initialized;
    }
    return 19 | 0;
  } };
})();
export const initialized = use(result);
