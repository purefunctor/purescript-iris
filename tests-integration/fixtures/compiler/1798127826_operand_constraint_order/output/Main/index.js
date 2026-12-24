export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function first(dictionary) {
  return dictionary.first;
}
export function second(dictionary) {
  return dictionary.second;
}
export function combine(dictionary) {
  return dictionary.combine;
}
export function bind(dictionary) {
  return dictionary.bind;
}
export function wrap(dictionary) {
  return dictionary.wrap;
}
export function map($function) {
  return ($box) => {
    if ($box.tag === "Box") {
      const { _1: value } = $box;
      return {
        tag: "Box",
        _1: $function(value)
      };
    } else {
      throw new Error("Pattern match failure");
    }
  };
}
export function apply($box) {
  if ($box.tag === "Box") {
    const { _1: $function } = $box;
    return ($box$1) => {
      if ($box$1.tag === "Box") {
        const { _1: value } = $box$1;
        return {
          tag: "Box",
          _1: $function(value)
        };
      } else {
        throw new Error("Pattern match failure");
      }
    };
  } else {
    throw new Error("Pattern match failure");
  }
}
export function keep($int) {
  return (value) => {
    return value;
  };
}
export function usePolymorphic($function) {
  return (value) => {
    return $function(value);
  };
}
export function infix_(firstADict) {
  return (secondADict) => {
    return (x) => (y) => /* @__PURE__ */ combine(combineInt)(/* @__PURE__ */ first(firstADict)(x))(/* @__PURE__ */ second(secondADict)(y));
  };
}
export function bound(firstADict) {
  return (bindMDict) => {
    return (wrapMDict) => {
      return (x) => /* @__PURE__ */ bind(bindMDict)(/* @__PURE__ */ wrap(wrapMDict)(/* @__PURE__ */ first(firstADict)(x)))((value) => /* @__PURE__ */ wrap(wrapMDict)(value));
    };
  };
}
export function mapped(firstADict) {
  return (secondADict) => {
    return (x) => (y) => apply(map((left) => (right) => ({
      tag: "Pair",
      _1: left,
      _2: right
    }))({
      tag: "Box",
      _1: /* @__PURE__ */ first(firstADict)(x)
    }))({
      tag: "Box",
      _1: /* @__PURE__ */ second(secondADict)(y)
    });
  };
}
export function polymorphic(firstADict) {
  return (secondADict) => {
    return (x) => (y) => usePolymorphic(keep(/* @__PURE__ */ first(firstADict)(x)))(/* @__PURE__ */ second(secondADict)(y));
  };
}
export const firstInt = { first: (value) => value };
export const secondString = { second: ($string) => 20 | 0 };
export const combineInt = { combine: (left) => ($int) => left };
export const bindBox = /* @__PURE__ */ (() => {
  return { bind: ($box) => {
    if ($box.tag === "Box") {
      const { _1: value } = $box;
      return (next) => {
        return next(value);
      };
    } else {
      throw new Error("Pattern match failure");
    }
  } };
})();
export const wrapBox = { wrap: Box };
export const infixResult = /* @__PURE__ */ infix_(firstInt)(secondString)(1 | 0)("a");
export const boundResult = (() => {
  const $scrutinee = /* @__PURE__ */ bound(firstInt)(bindBox)(wrapBox)(2 | 0);
  if ($scrutinee.tag === "Box") {
    const { _1: value } = $scrutinee;
    return value;
  }
  throw new Error("Pattern match failure");
})();
export const mappedResult = (() => {
  const $scrutinee = /* @__PURE__ */ mapped(firstInt)(secondString)(3 | 0)("a");
  if ($scrutinee.tag === "Box" && $scrutinee._1.tag === "Pair") {
    const { _1: left } = $scrutinee._1;
    return left;
  }
  throw new Error("Pattern match failure");
})();
export const polymorphicResult = /* @__PURE__ */ polymorphic(firstInt)(secondString)(1 | 0)("a");
