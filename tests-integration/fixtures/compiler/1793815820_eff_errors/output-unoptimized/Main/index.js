import * as $runtime from "../runtime.js";
import "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
function say(report) {
  return (message) => {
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
}
function describe(section88) {
  if (section88.tag === "Left") {
    return "left " + section88._1;
  }
  if (section88.tag === "Right") {
    return "right " + showIntDictShow(section88._1);
  }
  throw $runtime.patternFailure();
}
function program(report) {
  const effArgument = say(report)("before fail");
  const effArgument$1 = say(report)("after fail");
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const environment$1 = environment;
        return {
          tag: "Bind",
          _1: {
            tag: "Catch",
            _1: {
              tag: "Run",
              _1: () => {
                const environment$2 = environment$1;
                const environment$3 = environment$2;
                const environment$4 = environment$3;
                return {
                  tag: "Bind",
                  _1: effArgument(environment$4),
                  _2: (firstValue) => ({
                    tag: "Throw",
                    _1: "boom"
                  })
                };
              }
            },
            _2: (caughtError) => {
              return {
                tag: "Run",
                _1: () => {
                  const error = caughtError;
                  const effArgument$2 = say(report)("caught " + error);
                  const environment$5 = environment$1;
                  return {
                    tag: "Bind",
                    _1: effArgument$2(environment$5),
                    _2: ($unit) => ({
                      tag: "Pure",
                      _1: 7 | 0
                    })
                  };
                }
              };
            }
          },
          _2: (recovered) => {
            return {
              tag: "Run",
              _1: () => {
                const effArgument$3 = say(report)("recovered " + showIntDictShow(recovered));
                const environment$6 = environment;
                return {
                  tag: "Bind",
                  _1: effArgument$3(environment$6),
                  _2: ($unit$1) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const environment$7 = environment$6;
                        return {
                          tag: "Bind",
                          _1: {
                            tag: "Catch",
                            _1: {
                              tag: "Bind",
                              _1: {
                                tag: "Catch",
                                _1: {
                                  tag: "Throw",
                                  _1: "inner"
                                },
                                _2: (caughtError$1) => {
                                  const error$1 = caughtError$1;
                                  const $result = "mapped " + error$1;
                                  return {
                                    tag: "Throw",
                                    _1: $result
                                  };
                                }
                              },
                              _2: (attemptValue) => ({
                                tag: "Pure",
                                _1: {
                                  tag: "Right",
                                  _1: attemptValue
                                }
                              })
                            },
                            _2: (caughtError$2) => ({
                              tag: "Pure",
                              _1: {
                                tag: "Left",
                                _1: caughtError$2
                              }
                            })
                          },
                          _2: (mapped) => {
                            return {
                              tag: "Run",
                              _1: () => {
                                const effArgument$4 = say(report)(describe(mapped));
                                const environment$8 = environment$7;
                                return {
                                  tag: "Bind",
                                  _1: effArgument$4(environment$8),
                                  _2: ($unit$2) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const environment$9 = environment$8;
                                        return {
                                          tag: "Bind",
                                          _1: {
                                            tag: "Catch",
                                            _1: {
                                              tag: "Bind",
                                              _1: {
                                                tag: "Catch",
                                                _1: {
                                                  tag: "Throw",
                                                  _1: "first"
                                                },
                                                _2: (caughtError$3) => {
                                                  return {
                                                    tag: "Run",
                                                    _1: () => {
                                                      const error$2 = caughtError$3;
                                                      const effArgument$5 = "handled " + error$2;
                                                      return {
                                                        tag: "Throw",
                                                        _1: effArgument$5
                                                      };
                                                    }
                                                  };
                                                }
                                              },
                                              _2: (attemptValue$1) => ({
                                                tag: "Pure",
                                                _1: {
                                                  tag: "Right",
                                                  _1: attemptValue$1
                                                }
                                              })
                                            },
                                            _2: (caughtError$4) => ({
                                              tag: "Pure",
                                              _1: {
                                                tag: "Left",
                                                _1: caughtError$4
                                              }
                                            })
                                          },
                                          _2: (rethrown) => {
                                            return {
                                              tag: "Run",
                                              _1: () => {
                                                const effArgument$6 = say(report)(describe(rethrown));
                                                const environment$10 = environment$9;
                                                return {
                                                  tag: "Bind",
                                                  _1: effArgument$6(environment$10),
                                                  _2: ($unit$3) => {
                                                    return {
                                                      tag: "Run",
                                                      _1: () => {
                                                        const environment$11 = environment$10;
                                                        const attemptValue$2 = 3 | 0;
                                                        const $result$1 = {
                                                          tag: "Right",
                                                          _1: attemptValue$2
                                                        };
                                                        return {
                                                          tag: "Bind",
                                                          _1: {
                                                            tag: "Catch",
                                                            _1: {
                                                              tag: "Pure",
                                                              _1: $result$1
                                                            },
                                                            _2: (caughtError$5) => ({
                                                              tag: "Pure",
                                                              _1: {
                                                                tag: "Left",
                                                                _1: caughtError$5
                                                              }
                                                            })
                                                          },
                                                          _2: (succeeded) => {
                                                            return {
                                                              tag: "Run",
                                                              _1: () => {
                                                                const effArgument$7 = say(report)(describe(succeeded));
                                                                const environment$12 = environment$11;
                                                                return {
                                                                  tag: "Bind",
                                                                  _1: effArgument$7(environment$12),
                                                                  _2: ($unit$4) => {
                                                                    return {
                                                                      tag: "Run",
                                                                      _1: () => {
                                                                        const environment$13 = environment$12;
                                                                        return {
                                                                          tag: "Bind",
                                                                          _1: {
                                                                            tag: "Catch",
                                                                            _1: {
                                                                              tag: "Throw",
                                                                              _1: 42 | 0
                                                                            },
                                                                            _2: (caughtError$6) => {
                                                                              const value = caughtError$6;
                                                                              const $result$2 = value;
                                                                              return {
                                                                                tag: "Throw",
                                                                                _1: $result$2
                                                                              };
                                                                            }
                                                                          },
                                                                          _2: ($unit$5) => say(report)("after uncaught")(environment$13)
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
  const $action = Iris_Effect_Eff.launch({ onUncaught: (code) => report("uncaught " + showIntDictShow(code)) })(program(report));
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
const showIntDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
