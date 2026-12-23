export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Two = ($value0) => ($value1) => ({
  tag: "Two",
  _1: $value0,
  _2: $value1
});
export function a(dictionary) {
  return dictionary.a;
}
export function b(dictionary) {
  return dictionary.b;
}
export function c(dictionary) {
  return dictionary.c;
}
export function d(dictionary) {
  return dictionary.d;
}
export function aBox(aADict) {
  return (bADict) => {
    return { a: ($box) => 0 | 0 };
  };
}
export function aTwo(aADict) {
  return (cBDict) => {
    return { a: ($two) => 0 | 0 };
  };
}
export function join(left) {
  return ($int) => {
    return left;
  };
}
export function derived(cADict) {
  return (dADict) => {
    return (aADict) => {
      return (bADict) => {
        return (x) => (y) => join(/* @__PURE__ */ a(/* @__PURE__ */ aBox(aADict)(bADict))({
          tag: "Box",
          _1: x
        }))(join(/* @__PURE__ */ c(cADict)(y))(/* @__PURE__ */ d(dADict)(x)));
      };
    };
  };
}
export function repeated(bADict) {
  return (cADict) => {
    return (aADict) => {
      return (x) => (y) => join(/* @__PURE__ */ c(cADict)(y))(join(/* @__PURE__ */ a(/* @__PURE__ */ aBox(aADict)(bADict))({
        tag: "Box",
        _1: x
      }))(join(/* @__PURE__ */ b(bADict)(x))(/* @__PURE__ */ c(cADict)(y))));
    };
  };
}
export function nested(cBDict) {
  return (aADict) => {
    return (bADict) => {
      return (x) => (y) => /* @__PURE__ */ a(/* @__PURE__ */ aTwo(/* @__PURE__ */ aBox(aADict)(bADict))(cBDict))({
        tag: "Two",
        _1: {
          tag: "Box",
          _1: x
        },
        _2: y
      });
    };
  };
}
export function merged(cADict) {
  return (bADict) => {
    return (aADict) => {
      return (x) => (y) => join(/* @__PURE__ */ a(/* @__PURE__ */ aBox(aADict)(bADict))({
        tag: "Box",
        _1: x
      }))(join(/* @__PURE__ */ c(cADict)(y))(/* @__PURE__ */ b(bADict)(x)));
    };
  };
}
