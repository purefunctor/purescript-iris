import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import * as $runtime from "../runtime.js";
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
function $Throw($value0) {
  return {
    tag: "Throw",
    _1: $value0
  };
}
function describe(section58) {
  if (section58.tag === "Left") {
    const { _1: error } = section58;
    return "failed " + error;
  }
  if (section58.tag === "Right") {
    const { _1: value } = section58;
    return "succeeded " + /* @__PURE__ */ Data_Show_showIntImpl(value);
  }
  throw $runtime.patternFailure();
}
function guarded(release, body) {
  const effArgument = Iris_Effect_Eff.bracket((environment) => /* @__PURE__ */ $Pure(Data_Unit.unit))(($unit) => release)(($unit$1) => body);
  return (environment$1) => {
    return /* @__PURE__ */ $Run(() => {
      return {
        tag: "Catch",
        _1: /* @__PURE__ */ $Bind(effArgument(environment$1), (attemptValue) => /* @__PURE__ */ $Pure({
          tag: "Right",
          _1: attemptValue
        })),
        _2: (caughtError) => /* @__PURE__ */ $Pure({
          tag: "Left",
          _1: caughtError
        })
      };
    });
  };
}
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(((report$1) => {
    const report_ = (message) => {
      const effArgument = report$1(message);
      return (environment) => {
        return /* @__PURE__ */ $Run(() => {
          const value = effArgument();
          return /* @__PURE__ */ $Pure(value);
        });
      };
    };
    const effArgument$1 = guarded((environment$1) => /* @__PURE__ */ $Throw("release"), (environment$2) => /* @__PURE__ */ $Pure(1 | 0));
    return (environment$3) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument$1(environment$3), (releaseFailed) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$2 = report_("release fails: " + describe(releaseFailed));
            return /* @__PURE__ */ $Bind(effArgument$2(environment$3), ($unit) => {
              return /* @__PURE__ */ $Run(() => {
                const effArgument$3 = guarded((environment$4) => /* @__PURE__ */ $Pure(Data_Unit.unit), (environment$5) => /* @__PURE__ */ $Throw("body"));
                return /* @__PURE__ */ $Bind(effArgument$3(environment$3), (bodyFailed) => {
                  return /* @__PURE__ */ $Run(() => {
                    const effArgument$4 = report_("body fails: " + describe(bodyFailed));
                    return /* @__PURE__ */ $Bind(effArgument$4(environment$3), ($unit$1) => {
                      return /* @__PURE__ */ $Run(() => {
                        const effArgument$5 = guarded((environment$6) => /* @__PURE__ */ $Throw("release"), (environment$7) => /* @__PURE__ */ $Throw("body"));
                        return /* @__PURE__ */ $Bind(effArgument$5(environment$3), (bothFailed) => {
                          return /* @__PURE__ */ $Run(() => {
                            const effArgument$6 = report_("both fail: " + describe(bothFailed));
                            return /* @__PURE__ */ $Bind(effArgument$6(environment$3), ($unit$2) => {
                              return /* @__PURE__ */ $Run(() => {
                                const effArgument$7 = guarded((environment$8) => /* @__PURE__ */ $Pure(Data_Unit.unit), (environment$9) => /* @__PURE__ */ $Pure(2 | 0));
                                return /* @__PURE__ */ $Bind(effArgument$7(environment$3), (neitherFailed) => report_("neither fails: " + describe(neitherFailed))(environment$3));
                              });
                            });
                          });
                        });
                      });
                    });
                  });
                });
              });
            });
          });
        });
      });
    };
  })(report)));
}
