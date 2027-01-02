import * as $runtime from "../runtime.js";
import * as Data_Boolean from "../Data.Boolean/index.js";
import "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
function guardThenFail(action) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: action(environment),
          _2: (value) => {
            return {
              tag: "Run",
              _1: () => {
                {
                  const n = value;
                  if (n > (10 | 0)) {
                    return {
                      tag: "Pure",
                      _1: "big"
                    };
                  }
                }
                return {
                  tag: "Throw",
                  _1: "small"
                };
              }
            };
          }
        };
      }
    };
  };
}
function guardThenJust(action) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: action(environment),
          _2: (prior) => {
            return {
              tag: "Run",
              _1: () => {
                let value;
                $case: {
                  if (prior.tag === "Just") {
                    const { _1: hold } = prior;
                    if (hold === (1 | 0)) {
                      value = "same";
                      break $case;
                    }
                  }
                  if (prior.tag === "Just") {
                    value = "conflict";
                    break $case;
                  }
                  if (prior === "Nothing") {
                    const effArgument = () => {
                      return "missing";
                    };
                    value = effArgument();
                    break $case;
                  }
                  throw $runtime.patternFailure();
                }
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
}
function guardThenContinue(action) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const environment$1 = environment;
        return {
          tag: "Bind",
          _1: action(environment$1),
          _2: (value) => {
            return {
              tag: "Run",
              _1: () => {
                let $result;
                $guard: {
                  if (value > (10 | 0)) {
                    $result = "big";
                    break $guard;
                  }
                  if (Data_Boolean.otherwise) {
                    $result = "small";
                    break $guard;
                  }
                  throw $runtime.patternFailure();
                }
                const size = $result;
                const join = (label) => {
                  const effArgument = "size: " + label;
                  const $result$1 = effArgument;
                  const $value = {
                    tag: "Pure",
                    _1: $result$1
                  };
                  return () => {
                    return $value;
                  };
                };
                if (value === (0 | 0)) {
                  return {
                    tag: "Throw",
                    _1: "zero"
                  };
                }
                {
                  const n = value;
                  if (n > (10 | 0)) {
                    const effArgument$1 = size + "!";
                    const $result$2 = effArgument$1;
                    return join($result$2)();
                  }
                }
                const effArgument$2 = size + ".";
                const $result$3 = effArgument$2;
                return join($result$3)();
              }
            };
          }
        };
      }
    };
  };
}
function describe(section287) {
  if (section287.tag === "Succeeded") {
    return "succeeded " + section287._1;
  }
  if (section287.tag === "Failed") {
    return "failed " + section287._1;
  }
  if (section287 === "Cancelled") {
    return "cancelled";
  }
  if (section287.tag === "Died") {
    return "died";
  }
  throw $runtime.patternFailure();
}
export function run(report) {
  const check = (program) => {
    const $action = Iris_Effect_Eff.run(program)((composeArgument) => report(describe(composeArgument)));
    return () => {
      $action();
      return Data_Unit.unit;
    };
  };
  const effArgument = () => {
    return 30 | 0;
  };
  const $result = (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const value = effArgument();
        return {
          tag: "Pure",
          _1: value
        };
      }
    };
  };
  const $action$1 = check(guardThenFail($result));
  return () => {
    $action$1();
    const effArgument$1 = () => {
      return 3 | 0;
    };
    const $result$1 = (environment$1) => {
      return {
        tag: "Run",
        _1: () => {
          const value$1 = effArgument$1();
          return {
            tag: "Pure",
            _1: value$1
          };
        }
      };
    };
    const $action$2 = check(guardThenFail($result$1));
    $action$2();
    const $value = {
      tag: "Just",
      _1: 1 | 0
    };
    const effArgument$2 = () => {
      return $value;
    };
    const $result$2 = (environment$2) => {
      return {
        tag: "Run",
        _1: () => {
          const value$2 = effArgument$2();
          return {
            tag: "Pure",
            _1: value$2
          };
        }
      };
    };
    const $action$3 = check(guardThenJust($result$2));
    $action$3();
    const $value$1 = {
      tag: "Just",
      _1: 2 | 0
    };
    const effArgument$3 = () => {
      return $value$1;
    };
    const $result$3 = (environment$3) => {
      return {
        tag: "Run",
        _1: () => {
          const value$3 = effArgument$3();
          return {
            tag: "Pure",
            _1: value$3
          };
        }
      };
    };
    const $action$4 = check(guardThenJust($result$3));
    $action$4();
    const effArgument$4 = () => {
      return "Nothing";
    };
    const $result$4 = (environment$4) => {
      return {
        tag: "Run",
        _1: () => {
          const value$4 = effArgument$4();
          return {
            tag: "Pure",
            _1: value$4
          };
        }
      };
    };
    const $action$5 = check(guardThenJust($result$4));
    $action$5();
    const effArgument$5 = () => {
      return 30 | 0;
    };
    const $result$5 = (environment$5) => {
      return {
        tag: "Run",
        _1: () => {
          const value$5 = effArgument$5();
          return {
            tag: "Pure",
            _1: value$5
          };
        }
      };
    };
    const $action$6 = check(guardThenContinue($result$5));
    $action$6();
    const effArgument$6 = () => {
      return 10 | 0;
    };
    const $result$6 = (environment$6) => {
      return {
        tag: "Run",
        _1: () => {
          const value$6 = effArgument$6();
          return {
            tag: "Pure",
            _1: value$6
          };
        }
      };
    };
    const $action$7 = check(guardThenContinue($result$6));
    $action$7();
    const effArgument$7 = () => {
      return 0 | 0;
    };
    const $result$7 = (environment$7) => {
      return {
        tag: "Run",
        _1: () => {
          const value$7 = effArgument$7();
          return {
            tag: "Pure",
            _1: value$7
          };
        }
      };
    };
    return check(guardThenContinue($result$7))();
  };
}
