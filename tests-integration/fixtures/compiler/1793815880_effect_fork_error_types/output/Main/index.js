import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import * as $foreign from "./foreign.js";
import * as $runtime from "../runtime.js";
function delay(milliseconds) {
  return Iris_Effect_Eff.async((callback) => {
    const $action = setTimeout(milliseconds)(callback({
      tag: "Right",
      _1: Data_Unit.unit
    }));
    return () => {
      const identifier = $action();
      const effArgument = clearTimeout(identifier);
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
  });
}
function describe(section137) {
  if (section137.tag === "Left") {
    const { _1: error } = section137;
    return "failed " + error;
  }
  if (section137.tag === "Right") {
    const { _1: value } = section137;
    return "succeeded " + /* @__PURE__ */ Data_Show_showIntImpl(value);
  }
  $runtime.fail();
}
function describeExit(section179) {
  if (section179 === "Cancelled") {
    return "cancelled";
  }
  if (section179.tag === "Failed") {
    return "failed";
  }
  if (section179.tag === "Succeeded") {
    return "succeeded";
  }
  if (section179.tag === "Died") {
    return "died";
  }
  $runtime.fail();
}
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (code) => report("uncaught " + /* @__PURE__ */ Data_Show_showIntImpl(code)) })(((report$1) => {
    const effArgument = Iris_Effect_Eff.fork((environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Catch",
            _1: innerRelease(environment),
            _2: (caughtError) => ({
              tag: "Throw",
              _1: 1 | 0
            })
          };
        }
      };
    });
    return (environment$1) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment$1),
            _2: (mapped) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$1 = Iris_Effect_Eff.fork((environment$2) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        return {
                          tag: "Catch",
                          _1: innerCanceler(environment$2),
                          _2: (caughtError$1) => ({
                            tag: "Throw",
                            _1: 2 | 0
                          })
                        };
                      }
                    };
                  });
                  return {
                    tag: "Bind",
                    _1: effArgument$1(environment$1),
                    _2: (cancelled) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$2 = delay(20 | 0);
                          return {
                            tag: "Bind",
                            _1: effArgument$2(environment$1),
                            _2: ($unit) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const effArgument$3 = Iris_Effect_Eff.kill(mapped);
                                  return {
                                    tag: "Bind",
                                    _1: effArgument$3(environment$1),
                                    _2: ($unit$1) => {
                                      return {
                                        tag: "Run",
                                        _1: () => {
                                          const effArgument$4 = Iris_Effect_Eff.kill(cancelled);
                                          return {
                                            tag: "Bind",
                                            _1: effArgument$4(environment$1),
                                            _2: ($unit$2) => {
                                              return {
                                                tag: "Run",
                                                _1: () => {
                                                  const effArgument$5 = Iris_Effect_Eff.await(mapped);
                                                  return {
                                                    tag: "Bind",
                                                    _1: effArgument$5(environment$1),
                                                    _2: (joinedMapped) => {
                                                      return {
                                                        tag: "Run",
                                                        _1: () => {
                                                          const effArgument$6 = Iris_Effect_Eff.await(cancelled);
                                                          return {
                                                            tag: "Bind",
                                                            _1: effArgument$6(environment$1),
                                                            _2: (joinedCancelled) => {
                                                              return {
                                                                tag: "Run",
                                                                _1: () => {
                                                                  const effArgument$7 = report$1(describeExit(joinedMapped) + (", " + describeExit(joinedCancelled)));
                                                                  const $unit$3 = effArgument$7();
                                                                  const effArgument$8 = ((report$2) => {
                                                                    const effArgument$9 = Iris_Effect_Eff.fork((environment$3) => ({
                                                                      tag: "Throw",
                                                                      _1: "detached child failure"
                                                                    }));
                                                                    return (environment$4) => {
                                                                      return {
                                                                        tag: "Run",
                                                                        _1: () => {
                                                                          return {
                                                                            tag: "Bind",
                                                                            _1: effArgument$9(environment$4),
                                                                            _2: ($fiber) => {
                                                                              return {
                                                                                tag: "Run",
                                                                                _1: () => {
                                                                                  const $function = Iris_Effect_Eff.fork;
                                                                                  const effArgument$11 = delay(10 | 0);
                                                                                  const $result = (environment$5) => {
                                                                                    return {
                                                                                      tag: "Run",
                                                                                      _1: () => {
                                                                                        return {
                                                                                          tag: "Bind",
                                                                                          _1: effArgument$11(environment$5),
                                                                                          _2: (firstValue) => ({
                                                                                            tag: "Throw",
                                                                                            _1: "joined child failure"
                                                                                          })
                                                                                        };
                                                                                      }
                                                                                    };
                                                                                  };
                                                                                  const effArgument$10 = $function($result);
                                                                                  return {
                                                                                    tag: "Bind",
                                                                                    _1: effArgument$10(environment$4),
                                                                                    _2: (failing) => {
                                                                                      return {
                                                                                        tag: "Run",
                                                                                        _1: () => {
                                                                                          const $function$1 = Iris_Effect_Eff.fork;
                                                                                          const effArgument$13 = delay(10 | 0);
                                                                                          const $result$1 = (environment$6) => {
                                                                                            return {
                                                                                              tag: "Run",
                                                                                              _1: () => {
                                                                                                return {
                                                                                                  tag: "Bind",
                                                                                                  _1: effArgument$13(environment$6),
                                                                                                  _2: (firstValue$1) => {
                                                                                                    return {
                                                                                                      tag: "Run",
                                                                                                      _1: () => {
                                                                                                        return {
                                                                                                          tag: "Pure",
                                                                                                          _1: 5 | 0
                                                                                                        };
                                                                                                      }
                                                                                                    };
                                                                                                  }
                                                                                                };
                                                                                              }
                                                                                            };
                                                                                          };
                                                                                          const effArgument$12 = $function$1($result$1);
                                                                                          return {
                                                                                            tag: "Bind",
                                                                                            _1: effArgument$12(environment$4),
                                                                                            _2: (succeeding) => {
                                                                                              return {
                                                                                                tag: "Run",
                                                                                                _1: () => {
                                                                                                  const effArgument$14 = Iris_Effect_Eff.fork(innerRelease);
                                                                                                  return {
                                                                                                    tag: "Bind",
                                                                                                    _1: effArgument$14(environment$4),
                                                                                                    _2: (guarded) => {
                                                                                                      return {
                                                                                                        tag: "Run",
                                                                                                        _1: () => {
                                                                                                          const effArgument$15 = delay(20 | 0);
                                                                                                          return {
                                                                                                            tag: "Bind",
                                                                                                            _1: effArgument$15(environment$4),
                                                                                                            _2: ($unit$4) => {
                                                                                                              return {
                                                                                                                tag: "Run",
                                                                                                                _1: () => {
                                                                                                                  const effArgument$16 = Iris_Effect_Eff.kill(guarded);
                                                                                                                  return {
                                                                                                                    tag: "Bind",
                                                                                                                    _1: effArgument$16(environment$4),
                                                                                                                    _2: ($unit$5) => {
                                                                                                                      return {
                                                                                                                        tag: "Run",
                                                                                                                        _1: () => {
                                                                                                                          const effArgument$17 = Iris_Effect_Eff.join(failing);
                                                                                                                          return {
                                                                                                                            tag: "Bind",
                                                                                                                            _1: {
                                                                                                                              tag: "Catch",
                                                                                                                              _1: {
                                                                                                                                tag: "Bind",
                                                                                                                                _1: effArgument$17(environment$4),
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
                                                                                                                            _2: (joinedFailing) => {
                                                                                                                              return {
                                                                                                                                tag: "Run",
                                                                                                                                _1: () => {
                                                                                                                                  const effArgument$18 = Iris_Effect_Eff.join(succeeding);
                                                                                                                                  return {
                                                                                                                                    tag: "Bind",
                                                                                                                                    _1: {
                                                                                                                                      tag: "Catch",
                                                                                                                                      _1: {
                                                                                                                                        tag: "Bind",
                                                                                                                                        _1: effArgument$18(environment$4),
                                                                                                                                        _2: (attemptValue$1) => ({
                                                                                                                                          tag: "Pure",
                                                                                                                                          _1: {
                                                                                                                                            tag: "Right",
                                                                                                                                            _1: attemptValue$1
                                                                                                                                          }
                                                                                                                                        })
                                                                                                                                      },
                                                                                                                                      _2: (caughtError$3) => ({
                                                                                                                                        tag: "Pure",
                                                                                                                                        _1: {
                                                                                                                                          tag: "Left",
                                                                                                                                          _1: caughtError$3
                                                                                                                                        }
                                                                                                                                      })
                                                                                                                                    },
                                                                                                                                    _2: (joinedSucceeding) => {
                                                                                                                                      return {
                                                                                                                                        tag: "Run",
                                                                                                                                        _1: () => {
                                                                                                                                          const $function$2 = Iris_Effect_Eff.fork;
                                                                                                                                          const effArgument$20 = Iris_Effect_Eff.join(guarded);
                                                                                                                                          const $result$2 = (environment$7) => {
                                                                                                                                            return {
                                                                                                                                              tag: "Run",
                                                                                                                                              _1: () => {
                                                                                                                                                return {
                                                                                                                                                  tag: "Catch",
                                                                                                                                                  _1: {
                                                                                                                                                    tag: "Bind",
                                                                                                                                                    _1: effArgument$20(environment$7),
                                                                                                                                                    _2: (attemptValue$2) => ({
                                                                                                                                                      tag: "Pure",
                                                                                                                                                      _1: {
                                                                                                                                                        tag: "Right",
                                                                                                                                                        _1: attemptValue$2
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
                                                                                                                                                };
                                                                                                                                              }
                                                                                                                                            };
                                                                                                                                          };
                                                                                                                                          const effArgument$19 = $function$2($result$2);
                                                                                                                                          return {
                                                                                                                                            tag: "Bind",
                                                                                                                                            _1: effArgument$19(environment$4),
                                                                                                                                            _2: (joining) => {
                                                                                                                                              return {
                                                                                                                                                tag: "Run",
                                                                                                                                                _1: () => {
                                                                                                                                                  const effArgument$21 = Iris_Effect_Eff.await(joining);
                                                                                                                                                  return {
                                                                                                                                                    tag: "Bind",
                                                                                                                                                    _1: effArgument$21(environment$4),
                                                                                                                                                    _2: (joinedGuarded) => {
                                                                                                                                                      return {
                                                                                                                                                        tag: "Run",
                                                                                                                                                        _1: () => {
                                                                                                                                                          const effArgument$22 = report$2(describe(joinedFailing) + (", " + (describe(joinedSucceeding) + (", " + describeExit(joinedGuarded)))));
                                                                                                                                                          const $unit$6 = effArgument$22();
                                                                                                                                                          return {
                                                                                                                                                            tag: "Throw",
                                                                                                                                                            _1: "parent failure"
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
                                                                                    }
                                                                                  };
                                                                                }
                                                                              };
                                                                            }
                                                                          };
                                                                        }
                                                                      };
                                                                    };
                                                                  })(report$1);
                                                                  return {
                                                                    tag: "Bind",
                                                                    _1: {
                                                                      tag: "Catch",
                                                                      _1: effArgument$8(environment$1),
                                                                      _2: (caughtError$5) => {
                                                                        return {
                                                                          tag: "Run",
                                                                          _1: () => {
                                                                            const effArgument$23 = report$1("caught " + caughtError$5);
                                                                            const $unit$7 = effArgument$23();
                                                                            return {
                                                                              tag: "Throw",
                                                                              _1: 99 | 0
                                                                            };
                                                                          }
                                                                        };
                                                                      }
                                                                    },
                                                                    _2: ($int) => ({
                                                                      tag: "Pure",
                                                                      _1: Data_Unit.unit
                                                                    })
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
const setTimeout = $foreign["setTimeout"];
const clearTimeout = $foreign["clearTimeout"];
const showIntDictShow = Data_Show_showIntImpl;
const innerRelease = /* @__PURE__ */ (() => {
  return Iris_Effect_Eff.bracket((environment) => ({
    tag: "Pure",
    _1: Data_Unit.unit
  }))(($unit) => (environment$1) => ({
    tag: "Throw",
    _1: "release"
  }))(($unit$1) => {
    const effArgument = delay(1e3 | 0);
    return (environment$2) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment$2),
            _2: (firstValue) => {
              return {
                tag: "Run",
                _1: () => {
                  return {
                    tag: "Pure",
                    _1: 9 | 0
                  };
                }
              };
            }
          };
        }
      };
    };
  });
})();
const innerCanceler = /* @__PURE__ */ (() => {
  return /* @__PURE__ */ Iris_Effect_Eff.async(($function) => {
    const $value = (environment) => ({
      tag: "Throw",
      _1: "cleanup"
    });
    return () => {
      return $value;
    };
  });
})();
