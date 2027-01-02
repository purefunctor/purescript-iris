import * as $runtime from "../runtime.js";
import "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
function describe(section59) {
  if (section59.tag === "Succeeded") {
    return "succeeded " + Data_Show_showIntImpl(section59._1);
  }
  if (section59.tag === "Failed") {
    return "failed " + section59._1;
  }
  if (section59.tag === "Died") {
    return "died " + Effect_Exception.message(section59._1);
  }
  if (section59 === "Cancelled") {
    return "cancelled";
  }
  throw $runtime.patternFailure();
}
function transaction(report, cleanup, body) {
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
}
export function run(report) {
  const result = (exit) => {
    return report("result: " + describe(exit));
  };
  const check = (cleanup) => {
    return (body) => {
      const $action = Iris_Effect_Eff.run(transaction(report, cleanup, body))(result);
      return () => {
        $action();
        return Data_Unit.unit;
      };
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
  const $action$1 = check((environment$1) => ({
    tag: "Pure",
    _1: Data_Unit.unit
  }))((environment$2) => ({
    tag: "Pure",
    _1: 17 | 0
  }));
  return () => {
    $action$1();
    const $action$2 = check((environment$3) => ({
      tag: "Throw",
      _1: "commit failed"
    }))((environment$4) => ({
      tag: "Pure",
      _1: 42 | 0
    }));
    $action$2();
    const $action$3 = check((environment$5) => ({
      tag: "Throw",
      _1: "rollback failed"
    }))((environment$6) => ({
      tag: "Throw",
      _1: "body"
    }));
    $action$3();
    const effArgument = Effect_Exception.throwException(Effect_Exception.error("cleanup"));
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
    const $action$4 = check($result)((environment$8) => ({
      tag: "Throw",
      _1: "body"
    }));
    $action$4();
    const effArgument$1 = Effect_Exception.throwException(Effect_Exception.error("cleanup"));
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
    const effArgument$2 = Effect_Exception.throwException(Effect_Exception.error("body"));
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
    const $action$5 = $function$1($result$2);
    $action$5();
    const $action$6 = Iris_Effect_Eff.run(transaction(report, (environment$11) => ({
      tag: "Throw",
      _1: "rollback failed"
    }), pending))(result);
    const fiber = $action$6();
    const $action$7 = Iris_Effect_Eff.run(($environment) => Iris_Effect_Fiber.killStep(fiber))(($exit) => {
      return () => {
        return Data_Unit.unit;
      };
    });
    $action$7();
    return Data_Unit.unit;
  };
}
