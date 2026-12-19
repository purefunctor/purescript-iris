import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Parallel_Class from "../Control.Parallel.Class/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
export function concurrent(left) {
  return (right) => {
    return (use) => {
      const effArgument = /* @__PURE__ */ Control_Parallel_Class.sequential(Iris_Effect_Eff.parallelEff)(/* @__PURE__ */ Control_Apply.apply(Iris_Effect_Eff.applyParEff)(/* @__PURE__ */ Data_Functor.map(Iris_Effect_Eff.functorParEff)(($unit) => ($unit$1) => Data_Unit.unit)(/* @__PURE__ */ parallelParEffServicesStringEffDictParallel(left)))(/* @__PURE__ */ parallelParEffServicesStringEffDictParallel(right)));
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: effArgument(environment),
              _2: ($unit$2) => use(environment)
            };
          }
        };
      };
    };
  };
}
export function serial(left) {
  return (right) => {
    return (use) => {
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: left(environment),
              _2: (mappedValue) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const appliedFunction = (($unit) => ($unit$1) => Data_Unit.unit)(mappedValue);
                    return {
                      tag: "Bind",
                      _1: right(environment),
                      _2: (appliedArgument) => {
                        return {
                          tag: "Run",
                          _1: () => {
                            const $unit$2 = appliedFunction(appliedArgument);
                            return use(environment);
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
    };
  };
}
const parallelParEffServicesStringEffDictParallel = /* @__PURE__ */ Control_Parallel_Class.parallel(Iris_Effect_Eff.parallelEff);
