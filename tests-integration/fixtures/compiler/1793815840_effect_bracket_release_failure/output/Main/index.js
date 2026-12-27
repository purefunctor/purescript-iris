import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import * as $runtime from "../runtime.js";
function describe(section58) {
  if (section58.tag === "Left") {
    const { _1: error } = section58;
    return "failed " + error;
  }
  if (section58.tag === "Right") {
    const { _1: value } = section58;
    return "succeeded " + /* @__PURE__ */ Data_Show_showIntImpl(value);
  }
  $runtime.fail();
}
function guarded(release, body) {
  const effArgument = Iris_Effect_Eff.bracket((environment) => ({
    tag: "Pure",
    _1: Data_Unit.unit
  }))(($unit) => release)(($unit$1) => body);
  return (environment$1) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Catch",
          _1: {
            tag: "Bind",
            _1: effArgument(environment$1),
            _2: (attemptValue) => ({
              tag: "Pure",
              _1: {
                tag: "Right",
                _1: attemptValue
              }
            })
          },
          _2: (caughtError) => ({
            tag: "Pure",
            _1: {
              tag: "Left",
              _1: caughtError
            }
          })
        };
      }
    };
  };
}
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(((report$1) => {
    const report_ = (message) => {
      const effArgument = report$1(message);
      return (environment) => {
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
    };
    const effArgument$1 = guarded((environment$1) => ({
      tag: "Throw",
      _1: "release"
    }), (environment$2) => ({
      tag: "Pure",
      _1: 1 | 0
    }));
    return (environment$3) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument$1(environment$3),
            _2: (releaseFailed) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$2 = report_("release fails: " + describe(releaseFailed));
                  return {
                    tag: "Bind",
                    _1: effArgument$2(environment$3),
                    _2: ($unit) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$3 = guarded((environment$4) => ({
                            tag: "Pure",
                            _1: Data_Unit.unit
                          }), (environment$5) => ({
                            tag: "Throw",
                            _1: "body"
                          }));
                          return {
                            tag: "Bind",
                            _1: effArgument$3(environment$3),
                            _2: (bodyFailed) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const effArgument$4 = report_("body fails: " + describe(bodyFailed));
                                  return {
                                    tag: "Bind",
                                    _1: effArgument$4(environment$3),
                                    _2: ($unit$1) => {
                                      return {
                                        tag: "Run",
                                        _1: () => {
                                          const effArgument$5 = guarded((environment$6) => ({
                                            tag: "Throw",
                                            _1: "release"
                                          }), (environment$7) => ({
                                            tag: "Throw",
                                            _1: "body"
                                          }));
                                          return {
                                            tag: "Bind",
                                            _1: effArgument$5(environment$3),
                                            _2: (bothFailed) => {
                                              return {
                                                tag: "Run",
                                                _1: () => {
                                                  const effArgument$6 = report_("both fail: " + describe(bothFailed));
                                                  return {
                                                    tag: "Bind",
                                                    _1: effArgument$6(environment$3),
                                                    _2: ($unit$2) => {
                                                      return {
                                                        tag: "Run",
                                                        _1: () => {
                                                          const effArgument$7 = guarded((environment$8) => ({
                                                            tag: "Pure",
                                                            _1: Data_Unit.unit
                                                          }), (environment$9) => ({
                                                            tag: "Pure",
                                                            _1: 2 | 0
                                                          }));
                                                          return {
                                                            tag: "Bind",
                                                            _1: effArgument$7(environment$3),
                                                            _2: (neitherFailed) => report_("neither fails: " + describe(neitherFailed))(environment$3)
                                                          };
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
                }
              };
            }
          };
        }
      };
    };
  })(report)));
}
