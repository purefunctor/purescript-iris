import * as Data_Functor from "../Data.Functor/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
export function say(log) {
  return (message) => {
    const effArgument = {};
    const effArgument$1 = log(message);
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return effArgument$1(effArgument);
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
