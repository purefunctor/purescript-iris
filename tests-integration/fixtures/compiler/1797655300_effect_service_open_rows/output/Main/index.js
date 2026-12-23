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
export function segment(hasHttpInputDict) {
  return (freshConsoleInputDict) => {
    return (environment) => /* @__PURE__ */ http(hasHttpInputDict)(/* @__PURE__ */ Iris_Effect_Environment.insert({})({ reflectSymbol: ($proxy) => "Main.Console" })({})({})(1 | 0)(environment));
  };
}
export const closed = /* @__PURE__ */ segment({ getService: (environment) => environment["Main.Http"] })({})(/* @__PURE__ */ Iris_Effect_Environment.singleton({})({ reflectSymbol: ($proxy) => "Main.Http" })({})(2 | 0));
export const fromTail = /* @__PURE__ */ delegated({ getService: (environment) => environment["Main.Http"] })(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Console" })({})({})({ reflectSymbol: ($proxy) => "Main.Http" })({})({}))(3 | 0)(4 | 0));
export const fromVisible = visible(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Console" })({})({})({ reflectSymbol: ($proxy) => "Main.Http" })({})({}))(5 | 0)(6 | 0));
