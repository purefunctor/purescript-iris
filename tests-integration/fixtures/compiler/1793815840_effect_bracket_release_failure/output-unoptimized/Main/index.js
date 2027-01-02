import * as $runtime from "../runtime.js";
import "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
function describe(section58) {
  if (section58.tag === "Left") {
    return "failed " + section58._1;
  }
  if (section58.tag === "Right") {
    return "succeeded " + Data_Show.show(Data_Show.showInt)(section58._1);
  }
  throw $runtime.patternFailure();
}
function guarded(release) {
  return (body) => {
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
  };
}
function program(report) {
  const report_ = (message) => {
    const effArgument = report(message);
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
  }))((environment$2) => ({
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
                const environment$4 = environment$3;
                return {
                  tag: "Bind",
                  _1: effArgument$2(environment$4),
                  _2: ($unit) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$3 = guarded((environment$5) => ({
                          tag: "Pure",
                          _1: Data_Unit.unit
                        }))((environment$6) => ({
                          tag: "Throw",
                          _1: "body"
                        }));
                        const environment$7 = environment$4;
                        return {
                          tag: "Bind",
                          _1: effArgument$3(environment$7),
                          _2: (bodyFailed) => {
                            return {
                              tag: "Run",
                              _1: () => {
                                const effArgument$4 = report_("body fails: " + describe(bodyFailed));
                                const environment$8 = environment$7;
                                return {
                                  tag: "Bind",
                                  _1: effArgument$4(environment$8),
                                  _2: ($unit$1) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const effArgument$5 = guarded((environment$9) => ({
                                          tag: "Throw",
                                          _1: "release"
                                        }))((environment$10) => ({
                                          tag: "Throw",
                                          _1: "body"
                                        }));
                                        const environment$11 = environment$8;
                                        return {
                                          tag: "Bind",
                                          _1: effArgument$5(environment$11),
                                          _2: (bothFailed) => {
                                            return {
                                              tag: "Run",
                                              _1: () => {
                                                const effArgument$6 = report_("both fail: " + describe(bothFailed));
                                                const environment$12 = environment$11;
                                                return {
                                                  tag: "Bind",
                                                  _1: effArgument$6(environment$12),
                                                  _2: ($unit$2) => {
                                                    return {
                                                      tag: "Run",
                                                      _1: () => {
                                                        const effArgument$7 = guarded((environment$13) => ({
                                                          tag: "Pure",
                                                          _1: Data_Unit.unit
                                                        }))((environment$14) => ({
                                                          tag: "Pure",
                                                          _1: 2 | 0
                                                        }));
                                                        const environment$15 = environment$12;
                                                        return {
                                                          tag: "Bind",
                                                          _1: effArgument$7(environment$15),
                                                          _2: (neitherFailed) => report_("neither fails: " + describe(neitherFailed))(environment$15)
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
}
export function run(report) {
  const $action = Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(program(report));
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
