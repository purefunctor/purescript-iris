import * as Database from "../Database/index.js";
import * as Iris_Effect_Build from "../Iris.Effect.Build/index.js";
export function production(hasConfigRDict) {
  return Iris_Effect_Build.provide(/* @__PURE__ */ Database.live(hasConfigRDict))((environment) => {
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
}
export function canShip(hasInventoryRDict) {
  return (order) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const database = hasInventoryRDict.getService(environment);
          const effArgument = Database.isPaid(database)(order);
          const value = effArgument();
          return {
            tag: "Pure",
            _1: value
          };
        }
      };
    };
  };
}
