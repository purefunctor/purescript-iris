import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Parallel_Class from "../Control.Parallel.Class/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Symbol from "../Data.Symbol/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as $foreign from "./foreign.js";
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
    const effArgument = {};
    const effArgument$1 = build({})((environment) => {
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
          return effArgument$1(effArgument);
        }
      };
    };
  };
}
export function resource(serviceKeyValueKeyDict) {
  return (isSymbolKeyDict) => {
    return (consKeyValueRowAddedDict) => {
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
                return $function($result)((value) => $continue(insert(/* @__PURE__ */ Data_Symbol.reflectSymbol(isSymbolKeyDict)("Proxy"))(value)(environment)));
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
    return (consKeyValueRowAddedDict) => {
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
                      _2: (value) => $continue(insert(/* @__PURE__ */ Data_Symbol.reflectSymbol(isSymbolKeyDict)("Proxy"))(value)(environment))(environment$1)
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
    return (consKeyValueRowAddedDict) => {
      return (extendInputAddedOutputDict) => {
        return (value) => (environment) => ($continue) => $continue(insert(/* @__PURE__ */ Data_Symbol.reflectSymbol(isSymbolKeyDict)("Proxy"))(value)(environment));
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
                  _2: (added) => $continue(union(added)(environment))(environment$1)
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
    return (unionLeftAddedRightAddedAddedDict) => {
      return { group: ($both) => {
        if ($both.tag === "Both") {
          const { _1: left, _2: right } = $both;
          return /* @__PURE__ */ Control_Apply.apply(Iris_Effect_Eff.applyParEff)(/* @__PURE__ */ functorParEffInputErrorDictMap(union)(/* @__PURE__ */ group(groupLeftInputErrorLeftAddedDict)(left)))(/* @__PURE__ */ group(groupRightInputErrorRightAddedDict)(right));
        } else {
          throw new Error("Pattern match failure");
        }
      } };
    };
  };
}
export function groupEff(serviceKeyValueKeyDict) {
  return (isSymbolKeyDict) => {
    return (consKeyValueRowAddedDict) => {
      return { group: (make) => /* @__PURE__ */ functorParEffInputErrorDictMap((value) => insert(/* @__PURE__ */ Data_Symbol.reflectSymbol(isSymbolKeyDict)("Proxy"))(value)({}))(/* @__PURE__ */ Control_Parallel_Class.parallel(Iris_Effect_Eff.parallelEff)(make)) };
    };
  };
}
export function group1(failAboveTextQuoteServicesDict) {
  return { group: ($services) => Data_Unit.unit };
}
const insert = $foreign["insert"];
const union = $foreign["union"];
const functorParEffInputErrorDictMap = /* @__PURE__ */ Data_Functor.map(Iris_Effect_Eff.functorParEff);
