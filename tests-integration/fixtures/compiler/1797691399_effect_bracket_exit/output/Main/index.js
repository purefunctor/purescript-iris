import * as $runtime from "../runtime.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
function describe(section59) {
  if (section59.tag === "Succeeded") {
    const { _1: value } = section59;
    return "succeeded " + /* @__PURE__ */ Data_Show.show(Data_Show.showInt)(value);
  }
  if (section59.tag === "Failed") {
    const { _1: error } = section59;
    return "failed " + error;
  }
  if (section59.tag === "Died") {
    const { _1: defect } = section59;
    return "died " + Effect_Exception.message(defect);
  }
  if (section59 === "Cancelled") {
    return "cancelled";
  }
  throw $runtime.patternFailure();
}
function transaction(report) {
  return (cleanup) => {
    return (body) => {
      return Iris_Effect_Eff.bracketExit((environment) => ({
        tag: "Pure",
        _1: "tx"
      }))((resource) => {
        return (exit) => {
          const effArgument = report(resource + (" " + describe(exit)));
          return (environment$1) => {
            return {
              tag: "Run",
              _1: () => {
                const firstValue = effArgument();
                return {
                  tag: "Bind",
                  _1: cleanup(environment$1),
                  _2: (secondValue) => ({
                    tag: "Pure",
                    _1: secondValue
                  })
                };
              }
            };
          };
        };
      })(($string) => body);
    };
  };
}
export function run(report) {
  const result = (exit) => {
    return report("result: " + describe(exit));
  };
  const check = (cleanup) => {
    return (body) => {
      return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(transaction(report)(cleanup)(body))(result));
    };
  };
  const pending = Iris_Effect_Eff.async(($function) => {
    const $value = (environment) => ({
      tag: "Pure",
      _1: Data_Unit.unit
    });
    return () => {
      return $value;
    };
  });
  const $action = check((environment$1) => ({
    tag: "Pure",
    _1: Data_Unit.unit
  }))((environment$2) => ({
    tag: "Pure",
    _1: 17 | 0
  }));
  return () => {
    const $unit = $action();
    const $action$1 = check((environment$3) => ({
      tag: "Throw",
      _1: "commit failed"
    }))((environment$4) => ({
      tag: "Pure",
      _1: 42 | 0
    }));
    const $unit$1 = $action$1();
    const $action$2 = check((environment$5) => ({
      tag: "Throw",
      _1: "rollback failed"
    }))((environment$6) => ({
      tag: "Throw",
      _1: "body"
    }));
    const $unit$2 = $action$2();
    const effArgument = Effect_Exception.throw("cleanup");
    const $result = (environment$7) => {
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
    const $action$3 = check($result)((environment$8) => ({
      tag: "Throw",
      _1: "body"
    }));
    const $unit$3 = $action$3();
    const effArgument$1 = Effect_Exception.throw("cleanup");
    const $result$1 = (environment$9) => {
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
    const $function$1 = check($result$1);
    const effArgument$2 = Effect_Exception.throw("body");
    const $result$2 = (environment$10) => {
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
    const $action$4 = $function$1($result$2);
    const $unit$4 = $action$4();
    const $action$5 = Iris_Effect_Eff.run(transaction(report)((environment$11) => ({
      tag: "Throw",
      _1: "rollback failed"
    }))(pending))(result);
    const fiber = $action$5();
    return (/* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(Iris_Effect_Eff.kill(fiber))(($exit) => {
      const $value$1 = Data_Unit.unit;
      return () => {
        return $value$1;
      };
    })))();
  };
}
