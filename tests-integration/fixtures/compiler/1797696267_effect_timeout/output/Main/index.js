import * as $runtime from "../runtime.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Time from "../Iris.Effect.Time/index.js";
export function deadline(milliseconds) {
  return (action) => {
    return (report) => {
      const $action = Iris_Effect_Eff.run(Iris_Effect_Time.timeout(milliseconds)(action))((section96) => {
        if (section96.tag === "Succeeded" && section96._1 === "Nothing") {
          return report("expired");
        }
        if (section96.tag === "Succeeded" && section96._1.tag === "Just") {
          const { _1: value } = section96._1;
          return report(value);
        }
        if (section96.tag === "Failed") {
          const { _1: error } = section96;
          return report("failed: " + error);
        }
        if (section96.tag === "Died") {
          const { _1: defect$1 } = section96;
          return report("died: " + Effect_Exception.message(defect$1));
        }
        if (section96 === "Cancelled") {
          return report("cancelled");
        }
        throw $runtime.patternFailure();
      });
      return () => {
        $action();
        return Data_Unit.unit;
      };
    };
  };
}
export function expires(report) {
  const $function = Iris_Effect_Eff.finally;
  const effArgument = Iris_Effect_Time.sleep(0 | 0);
  const effArgument$1 = report("cleanup");
  const $result = (environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: effArgument(environment),
          _2: (firstValue) => {
            return {
              tag: "Run",
              _1: () => {
                const secondValue = effArgument$1();
                return {
                  tag: "Pure",
                  _1: secondValue
                };
              }
            };
          }
        };
      }
    };
  };
  const work = $function($result)(Iris_Effect_Eff.async(($function$1) => {
    const effArgument$2 = report("cancel");
    const $result$1 = (environment$1) => {
      return {
        tag: "Run",
        _1: () => {
          const value = effArgument$2();
          return {
            tag: "Pure",
            _1: value
          };
        }
      };
    };
    return () => {
      return $result$1;
    };
  }));
  return deadline(0 | 0)(work)(report);
}
export function finishes(report) {
  const $function = deadline(6e4 | 0);
  const $function$1 = Data_Functor.voidRight(Iris_Effect_Eff.functorEff)("early");
  const effArgument = report("setup");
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
  return $function(/* @__PURE__ */ $function$1($result))(report);
}
export const fails = /* @__PURE__ */ deadline(6e4 | 0)((environment) => ({
  tag: "Throw",
  _1: "early"
}));
export const cancelled = /* @__PURE__ */ deadline(6e4 | 0)(/* @__PURE__ */ Iris_Effect_Eff.fromExit("Cancelled"));
export const defect = /* @__PURE__ */ (() => {
  const $function = deadline(6e4 | 0);
  const effArgument = Effect_Exception.throw("broken");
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
  return $function($result);
})();
