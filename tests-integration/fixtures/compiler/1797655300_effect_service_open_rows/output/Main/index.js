import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function visible(environment) {
  return environment["Main.Console"];
}
export function delegated(hasHttpInputDict) {
  return hasHttpInputDict.getService;
}
export function http(hasHttpServicesDict) {
  return hasHttpServicesDict.getService;
}
export function segment(freshConsoleInputDict) {
  return (hasHttpInputDict) => {
    return (environment) => /* @__PURE__ */ http(hasHttpInputDict)(/* @__PURE__ */ Iris_Effect_Environment.insert({})(/* @__PURE__ */ $symbol("Main.Console"))({})({})(1 | 0)(environment));
  };
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
const $specialized0 = /* @__PURE__ */ Iris_Effect_Environment.join1({})(/* @__PURE__ */ $symbol("Main.Console"))({})({})(/* @__PURE__ */ $symbol("Main.Http"))({})({});
export const closed = /* @__PURE__ */ segment({})({ getService: (environment) => environment["Main.Http"] })(/* @__PURE__ */ Iris_Effect_Environment.singleton({})(/* @__PURE__ */ $symbol("Main.Http"))({})(2 | 0));
export const fromTail = /* @__PURE__ */ delegated({ getService: (environment) => environment["Main.Http"] })(/* @__PURE__ */ Iris_Effect_Environment.join($specialized0)(3 | 0)(4 | 0));
export const fromVisible = visible(/* @__PURE__ */ Iris_Effect_Environment.join($specialized0)(5 | 0)(6 | 0));
