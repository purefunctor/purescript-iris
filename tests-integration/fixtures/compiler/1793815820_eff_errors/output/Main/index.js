import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import * as $runtime from "../runtime.js";
function say(report, message) {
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
  $runtime.fail();
}
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (code) => report("uncaught " + /* @__PURE__ */ Data_Show_showIntImpl(code)) })(((report$1) => {
    const effArgument = say(report$1, "before fail");
    const effArgument$1 = say(report$1, "after fail");
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: {
              tag: "Catch",
              _1: {
                tag: "Run",
                _1: () => {
                  return {
                    tag: "Bind",
                    _1: effArgument(environment),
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
                    const effArgument$2 = say(report$1, "caught " + caughtError);
                    return {
                      tag: "Bind",
                      _1: effArgument$2(environment),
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
                  const effArgument$3 = say(report$1, "recovered " + /* @__PURE__ */ Data_Show_showIntImpl(recovered));
                  return {
                    tag: "Bind",
                    _1: effArgument$3(environment),
                    _2: ($unit$1) => {
                      return {
                        tag: "Run",
                        _1: () => {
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
                                  _2: (caughtError$1) => ({
                                    tag: "Throw",
                                    _1: "mapped " + caughtError$1
                                  })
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
                                  const effArgument$4 = say(report$1, describe(mapped));
                                  return {
                                    tag: "Bind",
                                    _1: effArgument$4(environment),
                                    _2: ($unit$2) => {
                                      return {
                                        tag: "Run",
                                        _1: () => {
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
                                                        const effArgument$5 = "handled " + caughtError$3;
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
                                                  const effArgument$6 = say(report$1, describe(rethrown));
                                                  return {
                                                    tag: "Bind",
                                                    _1: effArgument$6(environment),
                                                    _2: ($unit$3) => {
                                                      return {
                                                        tag: "Run",
                                                        _1: () => {
                                                          return {
                                                            tag: "Bind",
                                                            _1: {
                                                              tag: "Catch",
                                                              _1: {
                                                                tag: "Pure",
                                                                _1: {
                                                                  tag: "Right",
                                                                  _1: 3 | 0
                                                                }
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
                                                                  const effArgument$7 = say(report$1, describe(succeeded));
                                                                  return {
                                                                    tag: "Bind",
                                                                    _1: effArgument$7(environment),
                                                                    _2: ($unit$4) => {
                                                                      return {
                                                                        tag: "Run",
                                                                        _1: () => {
                                                                          return {
                                                                            tag: "Bind",
                                                                            _1: {
                                                                              tag: "Catch",
                                                                              _1: {
                                                                                tag: "Throw",
                                                                                _1: 42 | 0
                                                                              },
                                                                              _2: (caughtError$6) => ({
                                                                                tag: "Throw",
                                                                                _1: caughtError$6
                                                                              })
                                                                            },
                                                                            _2: ($unit$5) => say(report$1, "after uncaught")(environment)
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
  })(report)));
}
const showIntDictShow = Data_Show_showIntImpl;
