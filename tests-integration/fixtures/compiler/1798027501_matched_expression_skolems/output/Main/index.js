export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export const Nothing = "Nothing";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export function make($int) {
  return {
    tag: "Box",
    _1: (x) => x
  };
}
export function useIdentity(f) {
  return f(0 | 0);
}
export function useBox($box) {
  return 0 | 0;
}
export function length($array) {
  return 0 | 0;
}
export function namedField($box) {
  if ($box.tag === "Box" && $box._1 === "Nothing") {
    const { _1: value } = $box;
    return length([value]);
  }
  return 1 | 0;
}
export function namedOperand($pair) {
  if ($pair.tag === "Pair" && $pair._1 === "Nothing") {
    const { _1: value } = $pair;
    return length([value]);
  }
  return 1 | 0;
}
export const annotatedLet = (() => {
  const $scrutinee = make(1 | 0);
  if ($scrutinee.tag === "Box") {
    const { _1: f } = $scrutinee;
    return f(1 | 0);
  } else {
    throw new Error("Pattern match failure");
  }
})();
export const annotatedCase = /* @__PURE__ */ (() => {
  const $scrutinee = make(1 | 0);
  const box = $scrutinee;
  return useBox(box);
})();
export const annotatedBranches = /* @__PURE__ */ (() => {
  const $scrutinee = make(1 | 0);
  if ($scrutinee.tag === "Box") {
    const { _1: f } = $scrutinee;
    if (false) {
      return f(1 | 0);
    }
  }
  const box = $scrutinee;
  return 0 | 0;
})();
export const unannotatedLet = (() => {
  const $scrutinee = make(1 | 0);
  if ($scrutinee.tag === "Box") {
    const { _1: f } = $scrutinee;
    return useIdentity(f);
  } else {
    throw new Error("Pattern match failure");
  }
})();
export const unannotatedCase = /* @__PURE__ */ (() => {
  const $scrutinee = make(1 | 0);
  const box = $scrutinee;
  return useBox(box);
})();
export const unannotatedConstructor = (() => {
  const $scrutinee = make(1 | 0);
  if ($scrutinee.tag === "Box") {
    const { _1: f } = $scrutinee;
    return useIdentity(f);
  }
  throw new Error("Pattern match failure");
})();
export const unannotatedNested = /* @__PURE__ */ (() => {
  const $scrutinee = make(1 | 0);
  const outer = $scrutinee;
  const inner = outer;
  return useBox(inner);
})();
