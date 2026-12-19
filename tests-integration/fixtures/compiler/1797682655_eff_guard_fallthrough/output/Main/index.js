import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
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
                const n = value;
                let $result;
                $guard: {
                  if (n > (10 | 0)) {
                    $result = "big";
                    break $guard;
                  }
                  throw new Error("Pattern match failure");
                }
                return {
                  tag: "Pure",
                  _1: $result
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
                if (prior.tag === "Just") {
                  const { _1: hold } = prior;
                  let $result;
                  $guard: {
                    if (hold === (1 | 0)) {
                      $result = "same";
                      break $guard;
                    }
                    throw new Error("Pattern match failure");
                  }
                  return {
                    tag: "Pure",
                    _1: $result
                  };
                }
                if (prior.tag === "Just") {
                  return {
                    tag: "Pure",
                    _1: "conflict"
                  };
                }
                if (prior === "Nothing") {
                  return {
                    tag: "Throw",
                    _1: "missing"
                  };
                }
                throw new Error("Pattern match failure");
              }
            };
          }
        };
      }
    };
  };
}
export const run = Iris_Effect_Eff.run({});
