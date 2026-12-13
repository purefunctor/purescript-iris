import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
function worker(cleanup) {
  return Iris_Effect_Eff.async(($function) => {
    return () => {
      return cleanup;
    };
  });
}
export function scoped(first) {
  return (second) => {
    return (body) => {
      const $function = Iris_Effect_Eff.supervise;
      const effArgument = Iris_Effect_Eff.fork(worker(first));
      const $result = (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: effArgument(environment),
              _2: ($fiber) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const effArgument$1 = Iris_Effect_Eff.fork(Iris_Effect_Eff.fork(worker(second)));
                    return {
                      tag: "Bind",
                      _1: effArgument$1(environment),
                      _2: ($fiber$1) => body(environment)
                    };
                  }
                };
              }
            };
          }
        };
      };
      return $function($result);
    };
  };
}
export function nested(outer) {
  return (inner) => {
    return (between) => {
      const $function = Iris_Effect_Eff.supervise;
      const effArgument = Iris_Effect_Eff.fork(worker(outer));
      const $result = (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: effArgument(environment),
              _2: ($fiber) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const effArgument$1 = Iris_Effect_Eff.supervise(Iris_Effect_Eff.fork(worker(inner)));
                    return {
                      tag: "Bind",
                      _1: effArgument$1(environment),
                      _2: ($fiber$1) => between(environment)
                    };
                  }
                };
              }
            };
          }
        };
      };
      return $function($result);
    };
  };
}
