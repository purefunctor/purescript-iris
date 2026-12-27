import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
function nestedForks(depth) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        if (depth === (0 | 0)) {
          return {
            tag: "Pure",
            _1: 719 | 0
          };
        } else {
          const effArgument = Iris_Effect_Eff.fork(nestedForks(depth - (1 | 0) | 0));
          return {
            tag: "Bind",
            _1: effArgument(environment),
            _2: (child) => Iris_Effect_Eff.join(child)(environment)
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
          const effArgument = countdown(remaining - (1 | 0) | 0);
          return {
            tag: "Bind",
            _1: effArgument(environment$1),
            _2: (next) => ({
              tag: "Pure",
              _1: next + (1 | 0) | 0
            })
          };
        }
      };
    };
  }
}
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(((report$1) => {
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
                  const effArgument$1 = report$1("nested forks " + /* @__PURE__ */ Data_Show_showIntImpl(forked));
                  const $unit = effArgument$1();
                  const effArgument$2 = countdown(1e5 | 0);
                  return {
                    tag: "Bind",
                    _1: effArgument$2(environment),
                    _2: (counted) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$3 = report$1("binds " + /* @__PURE__ */ Data_Show_showIntImpl(counted));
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
  })(report)));
}
const showIntDictShow = Data_Show_showIntImpl;
