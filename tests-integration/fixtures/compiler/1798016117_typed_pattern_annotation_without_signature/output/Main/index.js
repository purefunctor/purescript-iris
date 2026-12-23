export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function describe($maybe) {
  if ($maybe.tag === "Just") {
    return "just";
  }
  if ($maybe === "Nothing") {
    return "nothing";
  }
  throw new Error("Pattern match failure");
}
export function equation($pair) {
  if ($pair.tag === "Pair" && $pair._1.tag === "Pair") {
    const { _1: value } = $pair._1;
    return describe(value);
  } else {
    throw new Error("Pattern match failure");
  }
}
export const nothing = "Nothing";
export const lambda = /* @__PURE__ */ (() => {
  return (($pair) => {
    if ($pair.tag === "Pair" && $pair._1.tag === "Pair") {
      const { _1: value } = $pair._1;
      return describe(value);
    } else {
      throw new Error("Pattern match failure");
    }
  })({
    tag: "Pair",
    _1: {
      tag: "Pair",
      _1: "Nothing",
      _2: 1 | 0
    },
    _2: 2 | 0
  });
})();
export const guard = (() => {
  if (nothing.tag === "Just") {
    const { _1: value } = nothing;
    return describe({
      tag: "Just",
      _1: value
    });
  }
  const value$1 = nothing;
  const $scrutinee = describe(value$1);
  const text = $scrutinee;
  return text;
  if (true) {
    return "other";
  }
  throw new Error("Pattern match failure");
})();
export const results = [
  equation({
    tag: "Pair",
    _1: {
      tag: "Pair",
      _1: "Nothing",
      _2: 1 | 0
    },
    _2: 2 | 0
  }),
  lambda,
  guard
];
