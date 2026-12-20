import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Concurrent from "../Iris.Effect.Concurrent/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as $foreign from "./foreign.js";
export function sleep(milliseconds) {
  return Iris_Effect_Eff.async((callback) => {
    const $action = startTimer(milliseconds)(callback({
      tag: "Right",
      _1: Data_Unit.unit
    }));
    return () => {
      const cancel = $action();
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            const value = cancel();
            return {
              tag: "Pure",
              _1: value
            };
          }
        };
      };
    };
  });
}
export function timeout(milliseconds) {
  return (action) => {
    return Iris_Effect_Concurrent.race(/* @__PURE__ */ Data_Functor.voidRight(Iris_Effect_Eff.functorEff)("Nothing")(sleep(milliseconds)))((environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: action(environment),
            _2: (mappedValue) => ({
              tag: "Pure",
              _1: {
                tag: "Just",
                _1: mappedValue
              }
            })
          };
        }
      };
    });
  };
}
const startTimer = $foreign["startTimer"];
