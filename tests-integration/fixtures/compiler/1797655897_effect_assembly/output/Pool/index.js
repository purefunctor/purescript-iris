import * as Data_Functor from "../Data.Functor/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function say(log) {
  return (message) => {
    const effArgument = log(message);
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return effArgument(Iris_Effect_Environment.none);
        }
      };
    };
  };
}
export function acquire(log) {
  return /* @__PURE__ */ Data_Functor.voidRight(Iris_Effect_Eff.functorEff)("primary")(say(log)("open"));
}
export function release(log) {
  return ($pool) => {
    return say(log)("close");
  };
}
