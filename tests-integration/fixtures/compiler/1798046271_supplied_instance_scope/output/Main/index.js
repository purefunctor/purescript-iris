export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function render(dictionary) {
  return dictionary.render;
}
export function secret(dictionary) {
  return dictionary.secret;
}
export function renderer(renderADict) {
  return { run: /* @__PURE__ */ render(renderADict) };
}
export function both($function) {
  return (value) => {
    return [/* @__PURE__ */ $function(renderInt)(value), /* @__PURE__ */ $function(renderBoolean)(true)];
  };
}
export function choose(renderADict) {
  return ($int) => ($int$1) => /* @__PURE__ */ render(renderADict);
}
export function ignore($int) {
  return (value) => {
    return value;
  };
}
export function add(left) {
  return ($int) => {
    return left;
  };
}
export function bind($int) {
  return (next) => {
    return [/* @__PURE__ */ next(renderInt)(1 | 0), /* @__PURE__ */ next(renderBoolean)(true)];
  };
}
export function map($function) {
  return ($int) => {
    return {
      tag: "Box",
      _1: [/* @__PURE__ */ $function(renderInt)(1 | 0), /* @__PURE__ */ $function(renderBoolean)(true)]
    };
  };
}
export const renderInt = { render: ($int) => "int" };
export const renderBoolean = { render: ($boolean) => "boolean" };
export const infixAccess = both((renderADict) => (/* @__PURE__ */ renderer(renderADict)).run)(1 | 0);
export const infixSecret = ignore((secretDict) => add(/* @__PURE__ */ secret(secretDict))(1 | 0))(2 | 0);
export const operatorBranch = both((renderADict) => /* @__PURE__ */ choose(renderADict)(1 | 0)(2 | 0))(3 | 0);
export const doBlock = /* @__PURE__ */ (() => {
  return bind((secretDict) => add(/* @__PURE__ */ secret(secretDict))(1 | 0))((renderADict) => {
    return (value) => {
      const result = /* @__PURE__ */ render(renderADict)(value);
      return result;
    };
  });
})();
export const adoBlock = /* @__PURE__ */ (() => {
  return map((renderADict) => {
    return (value) => {
      const result = /* @__PURE__ */ render(renderADict)(value);
      return result;
    };
  })((secretDict) => add(/* @__PURE__ */ secret(secretDict))(1 | 0));
})();
