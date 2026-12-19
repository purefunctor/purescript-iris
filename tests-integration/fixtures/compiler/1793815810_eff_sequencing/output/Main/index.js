import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import * as $foreign from "./foreign.js";
function throughMonad(monadMonadDict) {
  return (action) => /* @__PURE__ */ Control_Bind.bind(/* @__PURE__ */ monadMonadDict.Bind1())(action)((value) => /* @__PURE__ */ Control_Applicative.pure(/* @__PURE__ */ monadMonadDict.Applicative0())(value * (3 | 0) | 0));
}
function program(hasCounterServicesDict) {
  return (input) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const offset = hasCounterServicesDict.getService(environment);
          const effArgument = step("first")(input);
          const first = effArgument();
          const $function = throughMonad(Iris_Effect_Eff.monadEff);
          const effArgument$2 = first + offset | 0;
          const $result = (environment$1) => ({
            tag: "Pure",
            _1: effArgument$2
          });
          const effArgument$1 = /* @__PURE__ */ $function($result);
          return {
            tag: "Bind",
            _1: effArgument$1(environment),
            _2: (adjusted) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$3 = step("left")(adjusted);
                  const effArgument$4 = step("right")(offset);
                  const mappedValue = effArgument$3();
                  const appliedFunction = ((left) => (right) => left - right | 0)(mappedValue);
                  const appliedArgument = effArgument$4();
                  const result = appliedFunction(appliedArgument);
                  if (result > (0 | 0)) {
                    return {
                      tag: "Pure",
                      _1: result
                    };
                  } else {
                    return {
                      tag: "Throw",
                      _1: "negative result"
                    };
                  }
                }
              };
            }
          };
        }
      };
    };
  };
}
export function runOrdered($unit) {
  const environment = mark("environment")(/* @__PURE__ */ Iris_Effect_Environment.singleton({})({ reflectSymbol: ($proxy) => "Main.Counter" })({})(7 | 0));
  const stored = mark("program")({ action: /* @__PURE__ */ program({ getService: (environment$1) => environment$1["Main.Counter"] })(11 | 0) });
  const $function = Iris_Effect_Eff.launch({ onUncaught: failure })(environment);
  const effArgument = stored.action;
  const $result = (environment$2) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: effArgument(environment$2),
          _2: (result) => {
            return {
              tag: "Run",
              _1: () => {
                const effArgument$1 = complete(result);
                const value = effArgument$1();
                return {
                  tag: "Pure",
                  _1: value
                };
              }
            };
          }
        };
      }
    };
  };
  const $action = $function($result);
  return () => {
    const $fiber = $action();
    return Data_Unit.unit;
  };
}
const step = $foreign["step"];
const complete = $foreign["complete"];
const failure = $foreign["failure"];
const mark = $foreign["mark"];
export const provided = /* @__PURE__ */ (() => {
  const $function = Iris_Effect_Eff.launch({ onUncaught: failure })(Iris_Effect_Environment.none);
  const effArgument = /* @__PURE__ */ Iris_Effect_Environment.singleton({})({ reflectSymbol: ($proxy) => "Main.Counter" })({})(3 | 0);
  const effArgument$1 = /* @__PURE__ */ program({ getService: (environment) => environment["Main.Counter"] })(5 | 0);
  const $result = (environment$1) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: effArgument$1(effArgument),
          _2: (result) => {
            return {
              tag: "Run",
              _1: () => {
                const effArgument$2 = complete(result);
                const value = effArgument$2();
                return {
                  tag: "Pure",
                  _1: value
                };
              }
            };
          }
        };
      }
    };
  };
  const $action = $function($result);
  return () => {
    const $fiber = $action();
    return Data_Unit.unit;
  };
})();
