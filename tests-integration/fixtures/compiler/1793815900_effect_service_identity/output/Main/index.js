import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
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
const $specialized_Iris_Effect_Environment_join1_0 = { join: (left) => (right) => /* @__PURE__ */ Iris_Effect_Environment_insertKey("Services.Console")(left)(Iris_Effect_Environment_insertKey("Services.Http")(right)(Iris_Effect_Environment.none)) };
export const consoleValue = console(/* @__PURE__ */ Iris_Effect_Environment.join($specialized_Iris_Effect_Environment_join1_0)(19 | 0)(23 | 0));
export const httpValue = http(/* @__PURE__ */ Iris_Effect_Environment.join($specialized_Iris_Effect_Environment_join1_0)(19 | 0)(23 | 0));
export const reorderedValue = reordered(/* @__PURE__ */ Iris_Effect_Environment.join($specialized_Iris_Effect_Environment_join1_0)(42 | 0)(9 | 0));
export const aliasedValue = aliased(Iris_Effect_Environment_insertKey("Services.Console")(51 | 0)(Iris_Effect_Environment.none));
