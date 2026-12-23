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
export function join(left) {
  return ($int) => {
    return left;
  };
}
export function before(cADict) {
  return (dADict) => {
    return (aADict) => {
      return (bADict) => {
        return (x) => (y) => join(/* @__PURE__ */ a(aADict)(x))(join(/* @__PURE__ */ b(bADict)(y))(join(/* @__PURE__ */ c(cADict)(x))(/* @__PURE__ */ d(dADict)(y))));
      };
    };
  };
}
export function unrelated0(aADict) {
  return (bADict) => {
    return (x) => (y) => join(/* @__PURE__ */ a(aADict)(x))(/* @__PURE__ */ b(bADict)(y));
  };
}
export function unrelated1(aADict) {
  return (bADict) => {
    return (x) => (y) => join(/* @__PURE__ */ a(aADict)(x))(/* @__PURE__ */ b(bADict)(y));
  };
}
export function unrelated2(aADict) {
  return (bADict) => {
    return (x) => (y) => join(/* @__PURE__ */ a(aADict)(x))(/* @__PURE__ */ b(bADict)(y));
  };
}
export function unrelated3(aADict) {
  return (bADict) => {
    return (x) => (y) => join(/* @__PURE__ */ a(aADict)(x))(/* @__PURE__ */ b(bADict)(y));
  };
}
export function unrelated4(aADict) {
  return (bADict) => {
    return (x) => (y) => join(/* @__PURE__ */ a(aADict)(x))(/* @__PURE__ */ b(bADict)(y));
  };
}
export function unrelated5(aADict) {
  return (bADict) => {
    return (x) => (y) => join(/* @__PURE__ */ a(aADict)(x))(/* @__PURE__ */ b(bADict)(y));
  };
}
export function unrelated6(aADict) {
  return (bADict) => {
    return (x) => (y) => join(/* @__PURE__ */ a(aADict)(x))(/* @__PURE__ */ b(bADict)(y));
  };
}
export function after(cADict) {
  return (dADict) => {
    return (bADict) => {
      return (aADict) => {
        return (x) => (y) => join(/* @__PURE__ */ a(aADict)(x))(join(/* @__PURE__ */ b(bADict)(y))(join(/* @__PURE__ */ c(cADict)(x))(/* @__PURE__ */ d(dADict)(y))));
      };
    };
  };
}
