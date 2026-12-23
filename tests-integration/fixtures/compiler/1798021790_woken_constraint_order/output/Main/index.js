export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Two = ($value0) => ($value1) => ({
  tag: "Two",
  _1: $value0,
  _2: $value1
});
export const Tag = ($value0) => ($value1) => ({
  tag: "Tag",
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
export function e(dictionary) {
  return dictionary.e;
}
export function trigger(dictionary) {
  return dictionary.trigger;
}
export function aTwo(bADict) {
  return (cBDict) => {
    return { a: ($two) => 0 | 0 };
  };
}
export function bBox(dADict) {
  return { b: ($box) => 0 | 0 };
}
export function cBox(eADict) {
  return { c: ($box) => 0 | 0 };
}
export function trigger1(bothTUVDict) {
  return { trigger: ($t) => ($u) => ($v) => 0 | 0 };
}
export function join(left) {
  return ($int) => {
    return left;
  };
}
export function before(dADict) {
  return (eBDict) => {
    return (x) => (y) => (u) => (v) => join(/* @__PURE__ */ a(/* @__PURE__ */ aTwo(/* @__PURE__ */ bBox(dADict))(/* @__PURE__ */ cBox(eBDict)))({
      tag: "Two",
      _1: u,
      _2: v
    }))(/* @__PURE__ */ triggerTagABBoxDictTrigger({
      tag: "Tag",
      _1: x,
      _2: y
    })(u)(v));
  };
}
export function unrelated0(dADict) {
  return (eADict) => {
    return (x) => (y) => join(/* @__PURE__ */ d(dADict)(x))(/* @__PURE__ */ e(eADict)(y));
  };
}
export function unrelated1(dADict) {
  return (eADict) => {
    return (x) => (y) => join(/* @__PURE__ */ d(dADict)(x))(/* @__PURE__ */ e(eADict)(y));
  };
}
export function unrelated2(dADict) {
  return (eADict) => {
    return (x) => (y) => join(/* @__PURE__ */ d(dADict)(x))(/* @__PURE__ */ e(eADict)(y));
  };
}
export function unrelated3(dADict) {
  return (eADict) => {
    return (x) => (y) => join(/* @__PURE__ */ d(dADict)(x))(/* @__PURE__ */ e(eADict)(y));
  };
}
export function unrelated4(dADict) {
  return (eADict) => {
    return (x) => (y) => join(/* @__PURE__ */ d(dADict)(x))(/* @__PURE__ */ e(eADict)(y));
  };
}
export function unrelated5(dADict) {
  return (eADict) => {
    return (x) => (y) => join(/* @__PURE__ */ d(dADict)(x))(/* @__PURE__ */ e(eADict)(y));
  };
}
export function after(dADict) {
  return (eBDict) => {
    return (x) => (y) => (u) => (v) => join(/* @__PURE__ */ a(/* @__PURE__ */ aTwo(/* @__PURE__ */ bBox(dADict))(/* @__PURE__ */ cBox(eBDict)))({
      tag: "Two",
      _1: u,
      _2: v
    }))(/* @__PURE__ */ triggerTagABBoxDictTrigger({
      tag: "Tag",
      _1: x,
      _2: y
    })(u)(v));
  };
}
export function helper1(triggerTUVDict) {
  return /* @__PURE__ */ trigger(triggerTUVDict);
}
export function helper2(triggerTUVDict) {
  return /* @__PURE__ */ trigger(triggerTUVDict);
}
export function use1(dADict) {
  return (eBDict) => {
    return (x) => (y) => (u) => (v) => join(/* @__PURE__ */ a(/* @__PURE__ */ aTwo(/* @__PURE__ */ bBox(dADict))(/* @__PURE__ */ cBox(eBDict)))({
      tag: "Two",
      _1: u,
      _2: v
    }))(/* @__PURE__ */ helper1(triggerTagABBoxDict)({
      tag: "Tag",
      _1: x,
      _2: y
    })(u)(v));
  };
}
export function use2(dADict) {
  return (eBDict) => {
    return (x) => (y) => (u) => (v) => join(/* @__PURE__ */ a(/* @__PURE__ */ aTwo(/* @__PURE__ */ bBox(dADict))(/* @__PURE__ */ cBox(eBDict)))({
      tag: "Two",
      _1: u,
      _2: v
    }))(/* @__PURE__ */ helper2(triggerTagABBoxDict)({
      tag: "Tag",
      _1: x,
      _2: y
    })(u)(v));
  };
}
export function flipped(dBDict) {
  return (eADict) => {
    return (x) => (y) => (u) => (v) => join(/* @__PURE__ */ a(/* @__PURE__ */ aTwo(/* @__PURE__ */ bBox(dBDict))(/* @__PURE__ */ cBox(eADict)))({
      tag: "Two",
      _1: v,
      _2: u
    }))(/* @__PURE__ */ triggerTagABBoxDictTrigger({
      tag: "Tag",
      _1: x,
      _2: y
    })(u)(v));
  };
}
export function lateWoken(dBDict) {
  return (dADict) => {
    return (eBDict) => {
      return (x) => {
        return (y) => {
          return (u) => {
            return (v) => {
              const bBoxDict = /* @__PURE__ */ bBox(dADict);
              return join(/* @__PURE__ */ b(/* @__PURE__ */ bBox(dBDict))(v))(join(/* @__PURE__ */ a(/* @__PURE__ */ aTwo(bBoxDict)(/* @__PURE__ */ cBox(eBDict)))({
                tag: "Two",
                _1: u,
                _2: v
              }))(join(/* @__PURE__ */ d(dADict)(x))(join(/* @__PURE__ */ b(bBoxDict)(u))(/* @__PURE__ */ triggerTagABBoxDictTrigger({
                tag: "Tag",
                _1: x,
                _2: y
              })(u)(v)))));
            };
          };
        };
      };
    };
  };
}
export const bothTypeTypeTypeTagBoxBox = {};
const triggerTagABBoxDict = /* @__PURE__ */ trigger1(bothTypeTypeTypeTagBoxBox);
const triggerTagABBoxDictTrigger = /* @__PURE__ */ trigger(triggerTagABBoxDict);
