import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function console(environment) {
  return environment["Services.Console"];
}
export function http(environment) {
  return environment["Services.Http"];
}
export function reordered(environment) {
  return environment["Services.Console"];
}
export function aliased(environment) {
  return environment["Services.Console"];
}
export const consoleValue = console(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.Console" })({})({})({ reflectSymbol: ($proxy) => "Services.Http" })({})({}))(19 | 0)(23 | 0));
export const httpValue = http(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.Console" })({})({})({ reflectSymbol: ($proxy) => "Services.Http" })({})({}))(19 | 0)(23 | 0));
export const reorderedValue = reordered(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.Console" })({})({})({ reflectSymbol: ($proxy) => "Services.Http" })({})({}))(42 | 0)(9 | 0));
export const aliasedValue = aliased(/* @__PURE__ */ Iris_Effect_Environment.singleton({})({ reflectSymbol: ($proxy) => "Services.Console" })({})(51 | 0));
