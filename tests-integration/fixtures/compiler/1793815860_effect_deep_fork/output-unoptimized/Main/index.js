import "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
function nestedForks(depth) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const value = depth;
        if (value === (0 | 0)) {
          return {
            tag: "Pure",
            _1: 719 | 0
          };
        } else {
          const effArgument = Iris_Effect_Eff.fork(nestedForks(value - (1 | 0) | 0));
          const environment$1 = environment;
          return {
            tag: "Bind",
            _1: effArgument(environment$1),
            _2: (child) => Iris_Effect_Eff.join(child)(environment$1)
          };
        }
      }
    };
  };
}
function countdown(remaining) {
  if (remaining === (0 | 0)) {
    return (environment) => ({
      tag: "Pure",
      _1: 0 | 0
    });
  } else {
    return (environment$1) => {
      return {
        tag: "Run",
        _1: () => {
          const value = remaining;
          const effArgument = countdown(value - (1 | 0) | 0);
          const environment$2 = environment$1;
          return {
            tag: "Bind",
            _1: effArgument(environment$2),
            _2: (next) => {
              const effArgument$1 = next + (1 | 0) | 0;
              const $result = effArgument$1;
              return {
                tag: "Pure",
                _1: $result
              };
            }
          };
        }
      };
    };
  }
}
function program(report) {
  const effArgument = nestedForks(1e4 | 0);
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: effArgument(environment),
          _2: (forked) => {
            return {
              tag: "Run",
              _1: () => {
                const effArgument$1 = report("nested forks " + showIntDictShow(forked));
                const environment$1 = environment;
                effArgument$1();
                const effArgument$2 = countdown(1e5 | 0);
                const environment$2 = environment$1;
                return {
                  tag: "Bind",
                  _1: effArgument$2(environment$2),
                  _2: (counted) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$3 = report("binds " + showIntDictShow(counted));
                        const value = effArgument$3();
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
          }
        };
      }
    };
  };
}
export function run(report) {
  const $action = Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(program(report));
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
const showIntDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
