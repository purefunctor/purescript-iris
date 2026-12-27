import * as $runtime from "../runtime.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as $foreign from "./foreign.js";
function $Bind($value0, $value1) {
  return {
    tag: "Bind",
    _1: $value0,
    _2: $value1
  };
}
function $Pure($value0) {
  return {
    tag: "Pure",
    _1: $value0
  };
}
function $Run($value0) {
  return {
    tag: "Run",
    _1: $value0
  };
}
function say(report, message) {
  const effArgument = report(message);
  return (environment) => {
    return /* @__PURE__ */ $Run(() => {
      const value = effArgument();
      return /* @__PURE__ */ $Pure(value);
    });
  };
}
function sleep(report, label, milliseconds) {
  return Iris_Effect_Eff.async((callback) => {
    const $action = setTimeout(milliseconds)(callback({
      tag: "Right",
      _1: Data_Unit.unit
    }));
    return () => {
      const identifier = $action();
      const effArgument = say(report, "cancel " + label);
      const effArgument$1 = clearTimeout(identifier);
      return (environment) => {
        return /* @__PURE__ */ $Run(() => {
          return /* @__PURE__ */ $Bind(effArgument(environment), (firstValue) => {
            return /* @__PURE__ */ $Run(() => {
              const secondValue = effArgument$1();
              return /* @__PURE__ */ $Pure(secondValue);
            });
          });
        });
      };
    };
  });
}
function killed(report, label, body) {
  const effArgument = Iris_Effect_Eff.fork(body);
  return (environment) => {
    return /* @__PURE__ */ $Run(() => {
      return /* @__PURE__ */ $Bind(effArgument(environment), (fiber) => {
        return /* @__PURE__ */ $Run(() => {
          const effArgument$1 = Iris_Effect_Eff.kill(fiber);
          return /* @__PURE__ */ $Bind(effArgument$1(environment), ($unit) => {
            return /* @__PURE__ */ $Run(() => {
              const effArgument$2 = Iris_Effect_Eff.await(fiber);
              return /* @__PURE__ */ $Bind(effArgument$2(environment), (exit) => {
                return say(report, label + (" " + ((section177) => {
                  if (section177.tag === "Succeeded") {
                    return "succeeded";
                  }
                  if (section177.tag === "Failed") {
                    const { _1: error } = section177;
                    return "failed " + error;
                  }
                  if (section177 === "Cancelled") {
                    return "cancelled";
                  }
                  if (section177.tag === "Died") {
                    return "died";
                  }
                  throw $runtime.patternFailure();
                })(exit)))(environment);
              });
            });
          });
        });
      });
    });
  };
}
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(((report$1) => {
    const $function = Iris_Effect_Eff.bracket;
    const effArgument$1 = sleep(report$1, "acquire", 10 | 0);
    const effArgument$2 = say(report$1, "acquired");
    const $result = (environment) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument$1(environment), (firstValue) => /* @__PURE__ */ $Bind(effArgument$2(environment), (secondValue) => /* @__PURE__ */ $Pure(secondValue)));
      });
    };
    const effArgument = killed(report$1, "during acquire", $function($result)(($unit) => say(report$1, "released"))(($unit$1) => say(report$1, "used")));
    return (environment$1) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument(environment$1), ($unit$2) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$3 = killed(report$1, "during use", Iris_Effect_Eff.bracket(say(report$1, "acquired"))(($unit$3) => {
              const effArgument$4 = sleep(report$1, "release", 10 | 0);
              const effArgument$5 = say(report$1, "released");
              return (environment$2) => {
                return /* @__PURE__ */ $Run(() => {
                  return /* @__PURE__ */ $Bind(effArgument$4(environment$2), (firstValue$1) => /* @__PURE__ */ $Bind(effArgument$5(environment$2), (secondValue$1) => /* @__PURE__ */ $Pure(secondValue$1)));
                });
              };
            })(($unit$4) => {
              const effArgument$6 = sleep(report$1, "use", 1e3 | 0);
              const effArgument$7 = say(report$1, "used");
              return (environment$3) => {
                return /* @__PURE__ */ $Run(() => {
                  return /* @__PURE__ */ $Bind(effArgument$6(environment$3), (firstValue$2) => /* @__PURE__ */ $Bind(effArgument$7(environment$3), (secondValue$2) => /* @__PURE__ */ $Pure(secondValue$2)));
                });
              };
            }));
            return /* @__PURE__ */ $Bind(effArgument$3(environment$1), ($unit$5) => killed(report$1, "with failing release", Iris_Effect_Eff.bracket((environment$4) => /* @__PURE__ */ $Pure(Data_Unit.unit))(($unit$6) => (environment$5) => ({
              tag: "Throw",
              _1: "release failure"
            }))(($unit$7) => sleep(report$1, "use", 1e3 | 0)))(environment$1));
          });
        });
      });
    };
  })(report)));
}
const setTimeout = $foreign["setTimeout"];
const clearTimeout = $foreign["clearTimeout"];
