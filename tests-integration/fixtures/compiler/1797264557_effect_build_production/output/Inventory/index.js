import * as Database from "../Database/index.js";
import * as Iris_Effect_Build from "../Iris.Effect.Build/index.js";
export const production = /* @__PURE__ */ (() => {
  return Iris_Effect_Build.provide(Database.live)((environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Pure",
          _1: environment.database
        };
      }
    };
  });
})();
export const replica = /* @__PURE__ */ (() => {
  return Iris_Effect_Build.provide(Database.replica)((environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Pure",
          _1: environment.database
        };
      }
    };
  });
})();
