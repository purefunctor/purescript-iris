import * as $runtime from "../runtime.js";
export const Pattern = "Pattern";
export const Several = "Several";
export const Alternative = "Alternative";
export function walk(dictionary) {
  return dictionary.walk;
}
const $lazy_walkPattern = $runtime.binding("walkPattern", () => {
  let $result;
  $guard: {
    if (limit === (2 | 0)) {
      $result = ($pattern) => 1 | 0;
      break $guard;
    }
    if (true) {
      $result = /* @__PURE__ */ walk($lazy_walkPattern());
      break $guard;
    }
    throw new Error("Pattern match failure");
  }
  return { walk: $result };
});
const $lazy_walkSeveral = $runtime.binding("walkSeveral", () => {
  let $result;
  $guard: {
    if (limit > (0 | 0)) {
      if (limit > (1 | 0)) {
        $result = ($several) => 2 | 0;
        break $guard;
      }
    }
    if (true) {
      $result = /* @__PURE__ */ walk($lazy_walkSeveral());
      break $guard;
    }
    throw new Error("Pattern match failure");
  }
  return { walk: $result };
});
const $lazy_walkAlternative = $runtime.binding("walkAlternative", () => {
  let $result;
  $case: {
    {
      const n = limit;
      if (n > (0 | 0)) {
        if (n > (1 | 0)) {
          $result = ($alternative) => 3 | 0;
          break $case;
        }
      }
    }
    $result = /* @__PURE__ */ walk($lazy_walkAlternative());
    break $case;
  }
  return { walk: $result };
});
export const limit = 2 | 0;
export const walkPattern = $lazy_walkPattern();
export const walkSeveral = $lazy_walkSeveral();
export const walkAlternative = $lazy_walkAlternative();
export const walked = [
  /* @__PURE__ */ walk($lazy_walkPattern())("Pattern"),
  /* @__PURE__ */ walk($lazy_walkSeveral())("Several"),
  /* @__PURE__ */ walk($lazy_walkAlternative())("Alternative")
];
