import * as $runtime from "../runtime.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Parallel_Class from "../Control.Parallel.Class/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export const Both = ($value0) => ($value1) => ({
  tag: "Both",
  _1: $value0,
  _2: $value1
});
export function closed(assembly) {
  return assembly;
}
export function run(build) {
  return (action) => {
    const effArgument = build(Iris_Effect_Environment.none)((environment) => {
      return (environment$1) => {
        return {
          tag: "Run",
          _1: () => {
            return action(environment);
          }
        };
      };
    });
    return (environment$2) => {
      return {
        tag: "Run",
        _1: () => {
          return effArgument(Iris_Effect_Environment.none);
        }
      };
    };
  };
}
export function resource(serviceKeyValueKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonValueAddedDict) => {
      return (extendInputAddedOutputDict) => {
        return (acquire) => {
          return (release) => {
            return (environment) => {
              return ($continue) => {
                const $function = Iris_Effect_Eff.bracket((environment$1) => {
                  return {
                    tag: "Run",
                    _1: () => {
                      return acquire(environment);
                    }
                  };
                });
                const composeOuter = Iris_Effect_Eff.provide(environment);
                const $result = (composeArgument) => /* @__PURE__ */ composeOuter(/* @__PURE__ */ release(composeArgument));
                return $function($result)((value) => $continue(/* @__PURE__ */ Iris_Effect_Environment.insert(serviceKeyValueKeyDict)(isSymbolKeyDict)(singletonValueAddedDict)(extendInputAddedOutputDict)(value)(environment)));
              };
            };
          };
        };
      };
    };
  };
}
export function service(serviceKeyValueKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonValueAddedDict) => {
      return (extendInputAddedOutputDict) => {
        return (make) => {
          return (environment) => {
            return ($continue) => {
              return (environment$1) => {
                return {
                  tag: "Run",
                  _1: () => {
                    return {
                      tag: "Bind",
                      _1: make(environment),
                      _2: (value) => $continue(/* @__PURE__ */ Iris_Effect_Environment.insert(serviceKeyValueKeyDict)(isSymbolKeyDict)(singletonValueAddedDict)(extendInputAddedOutputDict)(value)(environment))(environment$1)
                    };
                  }
                };
              };
            };
          };
        };
      };
    };
  };
}
export function provide(serviceKeyValueKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonValueAddedDict) => {
      return (extendInputAddedOutputDict) => {
        return (value) => (environment) => ($continue) => $continue(/* @__PURE__ */ Iris_Effect_Environment.insert(serviceKeyValueKeyDict)(isSymbolKeyDict)(singletonValueAddedDict)(extendInputAddedOutputDict)(value)(environment));
      };
    };
  };
}
export function parallel(groupServicesInputErrorAddedDict) {
  return (extendInputAddedOutputDict) => {
    return (services) => {
      return (environment) => {
        return ($continue) => {
          const effArgument = /* @__PURE__ */ Control_Parallel_Class.sequential(Iris_Effect_Eff.parallelEff)(/* @__PURE__ */ group(groupServicesInputErrorAddedDict)(services));
          return (environment$1) => {
            return {
              tag: "Run",
              _1: () => {
                return {
                  tag: "Bind",
                  _1: effArgument(environment),
                  _2: (added) => $continue(/* @__PURE__ */ Iris_Effect_Environment.union(extendInputAddedOutputDict)(environment)(added))(environment$1)
                };
              }
            };
          };
        };
      };
    };
  };
}
export function discard(first) {
  return (next) => {
    return (environment) => {
      return ($continue) => {
        return first(environment)((middle) => {
          const $scrutinee = next(Data_Unit.unit);
          const second = $scrutinee;
          return second(middle)($continue);
        });
      };
    };
  };
}
export function group(dictionary) {
  return dictionary.group;
}
export function groupBoth(groupLeftInputErrorLeftAddedDict) {
  return (groupRightInputErrorRightAddedDict) => {
    return (extendLeftAddedRightAddedAddedDict) => {
      return { group: ($both) => {
        if ($both.tag === "Both") {
          const { _1: left, _2: right } = $both;
          return /* @__PURE__ */ Control_Apply.apply(Iris_Effect_Eff.applyParEff)(/* @__PURE__ */ functorParEffInputErrorDictMap(/* @__PURE__ */ Iris_Effect_Environment.union(extendLeftAddedRightAddedAddedDict))(/* @__PURE__ */ group(groupLeftInputErrorLeftAddedDict)(left)))(/* @__PURE__ */ group(groupRightInputErrorRightAddedDict)(right));
        } else {
          throw $runtime.patternFailure();
        }
      } };
    };
  };
}
export function groupEff(serviceKeyValueKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonValueAddedDict) => {
      return { group: (make) => /* @__PURE__ */ functorParEffInputErrorDictMap(/* @__PURE__ */ Iris_Effect_Environment.singleton(serviceKeyValueKeyDict)(isSymbolKeyDict)(singletonValueAddedDict))(/* @__PURE__ */ Control_Parallel_Class.parallel(Iris_Effect_Eff.parallelEff)(make)) };
    };
  };
}
export function groupServices(failAboveTextQuoteServicesDict) {
  return { group: ($services) => Data_Unit.unit };
}
const functorParEffInputErrorDictMap = /* @__PURE__ */ Data_Functor.map(Iris_Effect_Eff.functorParEff);
