import * as $foreign from "./foreign.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function offset(dictionary) {
  return dictionary.offset;
}
export function label(dictionary) {
  return dictionary.label;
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
export function anything($int) {
  return coerce(($argument0) => (value) => value);
}
export function useOffset($function) {
  return (value) => {
    return /* @__PURE__ */ $function(offsetInt)(value);
  };
}
export function later(offsetADict) {
  return (bindMDict) => {
    return (labelADict) => {
      return (offsetADict$1) => {
        return (combineADict) => {
          return (wrapMDict) => {
            return (x) => (y) => (z) => (w) => /* @__PURE__ */ bind(bindMDict)(/* @__PURE__ */ wrap(wrapMDict)(/* @__PURE__ */ offset(offsetADict)(x)))((left) => /* @__PURE__ */ bind(bindMDict)(/* @__PURE__ */ wrap(wrapMDict)(/* @__PURE__ */ label(labelADict)(y)))((middle) => /* @__PURE__ */ bind(bindMDict)(/* @__PURE__ */ wrap(wrapMDict)(/* @__PURE__ */ combine(combineADict)(z)(z)))((right) => /* @__PURE__ */ wrap(wrapMDict)({
              tag: "Pair",
              _1: {
                tag: "Pair",
                _1: left,
                _2: middle
              },
              _2: {
                tag: "Pair",
                _1: right,
                _2: /* @__PURE__ */ offset(offsetADict$1)(w)
              }
            }))));
          };
        };
      };
    };
  };
}
export const coerce = $foreign["coerce"];
export const offsetInt = { offset: (value) => value };
export const labelString = { label: ($string) => 20 | 0 };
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
export const anyOperand = useOffset(anything(1 | 0))(2 | 0);
