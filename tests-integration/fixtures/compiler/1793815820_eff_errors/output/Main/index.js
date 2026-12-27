import * as $runtime from "../runtime.js";
import "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
function $Bind($value0, $value1) {
  return {
    tag: "Bind",
    _1: $value0,
    _2: $value1
  };
}
function $Catch($value0, $value1) {
  return {
    tag: "Catch",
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
function say(report, message) {
  const effArgument = report(message);
  return (environment) => {
    return /* @__PURE__ */ $Run(() => {
      const value = effArgument();
      return /* @__PURE__ */ $Pure(value);
    });
  };
}
function describe(section88) {
  if (section88.tag === "Left") {
    const { _1: error } = section88;
    return "left " + error;
  }
  if (section88.tag === "Right") {
    const { _1: value } = section88;
    return "right " + /* @__PURE__ */ Data_Show_showIntImpl(value);
  }
  throw $runtime.patternFailure();
}
export function run(report) {
  const $action = Iris_Effect_Eff.launch({ onUncaught: (code) => report("uncaught " + /* @__PURE__ */ Data_Show_showIntImpl(code)) })(((report$1) => {
    const effArgument = say(report$1, "before fail");
    const effArgument$1 = say(report$1, "after fail");
    return (environment) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(/* @__PURE__ */ $Catch(/* @__PURE__ */ $Run(() => {
          return /* @__PURE__ */ $Bind(effArgument(environment), (firstValue) => /* @__PURE__ */ $Throw("boom"));
        }), (caughtError) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$2 = say(report$1, "caught " + caughtError);
            return /* @__PURE__ */ $Bind(effArgument$2(environment), ($unit) => /* @__PURE__ */ $Pure(7 | 0));
          });
        }), (recovered) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$3 = say(report$1, "recovered " + /* @__PURE__ */ Data_Show_showIntImpl(recovered));
            return /* @__PURE__ */ $Bind(effArgument$3(environment), ($unit$1) => {
              return /* @__PURE__ */ $Run(() => {
                return /* @__PURE__ */ $Bind(/* @__PURE__ */ $Catch(/* @__PURE__ */ $Bind(/* @__PURE__ */ $Catch(/* @__PURE__ */ $Throw("inner"), (caughtError$1) => /* @__PURE__ */ $Throw("mapped " + caughtError$1)), (attemptValue) => /* @__PURE__ */ $Pure({
                  tag: "Right",
                  _1: attemptValue
                })), (caughtError$2) => /* @__PURE__ */ $Pure({
                  tag: "Left",
                  _1: caughtError$2
                })), (mapped) => {
                  return /* @__PURE__ */ $Run(() => {
                    const effArgument$4 = say(report$1, describe(mapped));
                    return /* @__PURE__ */ $Bind(effArgument$4(environment), ($unit$2) => {
                      return /* @__PURE__ */ $Run(() => {
                        return /* @__PURE__ */ $Bind(/* @__PURE__ */ $Catch(/* @__PURE__ */ $Bind(/* @__PURE__ */ $Catch(/* @__PURE__ */ $Throw("first"), (caughtError$3) => {
                          return /* @__PURE__ */ $Run(() => {
                            const effArgument$5 = "handled " + caughtError$3;
                            return /* @__PURE__ */ $Throw(effArgument$5);
                          });
                        }), (attemptValue$1) => /* @__PURE__ */ $Pure({
                          tag: "Right",
                          _1: attemptValue$1
                        })), (caughtError$4) => /* @__PURE__ */ $Pure({
                          tag: "Left",
                          _1: caughtError$4
                        })), (rethrown) => {
                          return /* @__PURE__ */ $Run(() => {
                            const effArgument$6 = say(report$1, describe(rethrown));
                            return /* @__PURE__ */ $Bind(effArgument$6(environment), ($unit$3) => {
                              return /* @__PURE__ */ $Run(() => {
                                return /* @__PURE__ */ $Bind(/* @__PURE__ */ $Catch(/* @__PURE__ */ $Pure({
                                  tag: "Right",
                                  _1: 3 | 0
                                }), (caughtError$5) => /* @__PURE__ */ $Pure({
                                  tag: "Left",
                                  _1: caughtError$5
                                })), (succeeded) => {
                                  return /* @__PURE__ */ $Run(() => {
                                    const effArgument$7 = say(report$1, describe(succeeded));
                                    return /* @__PURE__ */ $Bind(effArgument$7(environment), ($unit$4) => {
                                      return /* @__PURE__ */ $Run(() => {
                                        return /* @__PURE__ */ $Bind(/* @__PURE__ */ $Catch(/* @__PURE__ */ $Throw(42 | 0), (caughtError$6) => /* @__PURE__ */ $Throw(caughtError$6)), ($unit$5) => say(report$1, "after uncaught")(environment));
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
            });
          });
        });
      });
    };
  })(report));
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
