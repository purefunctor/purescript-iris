import * as Data_Boolean from "../Data.Boolean/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function guardThenFail(action) {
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
export function guardThenJust(action) {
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
                  throw new Error("Pattern match failure");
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
export function guardThenContinue(action) {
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
                  throw new Error("Pattern match failure");
                }
                const size = $result;
                const join = (label) => {
                  const $value = {
                    tag: "Pure",
                    _1: "size: " + label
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
                    return (/* @__PURE__ */ join(size + "!"))();
                  }
                }
                return (/* @__PURE__ */ join(size + "."))();
              }
            };
          }
        };
      }
    };
  };
}
export const run = Iris_Effect_Eff.run(Iris_Effect_Environment.none);
