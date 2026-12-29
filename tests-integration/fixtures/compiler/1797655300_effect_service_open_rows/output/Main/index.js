import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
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
    return (environment) => /* @__PURE__ */ http(hasHttpInputDict)(/* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Console")(1 | 0)(environment));
  };
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
const $specialized_Iris_Effect_Environment_join1_0 = /* @__PURE__ */ Iris_Effect_Environment.join1({})(/* @__PURE__ */ $symbol("Main.Console"))({})({})(/* @__PURE__ */ $symbol("Main.Http"))({})({});
export const closed = /* @__PURE__ */ (() => {
  const environment = Iris_Effect_Environment_insertKey("Main.Http")(2 | 0)(Iris_Effect_Environment.none);
  return (/* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Console")(1 | 0)(environment))["Main.Http"];
})();
export const fromTail = (/* @__PURE__ */ Iris_Effect_Environment.join($specialized_Iris_Effect_Environment_join1_0)(3 | 0)(4 | 0))["Main.Http"];
export const fromVisible = visible(/* @__PURE__ */ Iris_Effect_Environment.join($specialized_Iris_Effect_Environment_join1_0)(5 | 0)(6 | 0));
