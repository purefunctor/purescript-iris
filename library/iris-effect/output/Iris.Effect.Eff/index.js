import * as $runtime from "../runtime.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import "../Control.Apply/index.js";
import * as Control_Category from "../Control.Category/index.js";
import "../Data.Boolean/index.js";
import * as Data_Newtype from "../Data.Newtype/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
function toStep(environment) {
  return (program) => {
    return program(environment);
  };
}
export function liftEffect(effect) {
  return ($environment) => ({
    tag: "Sync",
    _1: effect
  });
}
export function service(hasServiceServicesDict) {
  return (environment) => ({
    tag: "Pure",
    _1: hasServiceServicesDict.getService(environment)
  });
}
export function provide(environment) {
  return (program) => {
    return ($environment) => program(environment);
  };
}
export function expand(program) {
  return ($environment) => program(Iris_Effect_Environment.none);
}
export function capture(subsetSubsetServicesDict) {
  return (environment) => ({
    tag: "Pure",
    _1: environment
  });
}
export function within(hasServiceServicesDict) {
  return (newtypeServiceEnvironmentInnerDict) => {
    return (action) => {
      const effArgument = Data_Newtype.unwrap(newtypeServiceEnvironmentInnerDict);
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            const mappedValue = hasServiceServicesDict.getService(environment);
            const environment$1 = effArgument(mappedValue);
            return action(environment$1);
          }
        };
      };
    };
  };
}
export function call(hasServiceServicesDict) {
  return (operation) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const composeArgument = hasServiceServicesDict.getService(environment);
          return expand(operation(composeArgument))(environment);
        }
      };
    };
  };
}
export function local(hasServiceServicesDict) {
  return (serviceKeyServiceKeyDict) => {
    return (isSymbolKeyDict) => {
      return ($function) => (program) => (environment) => program(Iris_Effect_Environment.update(hasServiceServicesDict)(serviceKeyServiceKeyDict)(isSymbolKeyDict)($function)(environment));
    };
  };
}
export function fail(error) {
  return ($environment) => ({
    tag: "Throw",
    _1: error
  });
}
function $catch(program) {
  return (handler) => {
    return (environment) => ({
      tag: "Catch",
      _1: program(environment),
      _2: (error) => handler(error)(environment)
    });
  };
}
export function mapError($function) {
  return (program) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Catch",
            _1: program(environment),
            _2: (caughtError) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument = $function(caughtError);
                  return {
                    tag: "Throw",
                    _1: effArgument
                  };
                }
              };
            }
          };
        }
      };
    };
  };
}
export function attempt(program) {
  const composeOuter = Control_Applicative.pure(applicativeEff);
  return (environment) => {
    return {
      tag: "Catch",
      _1: {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: program(environment),
            _2: (mappedValue) => ({
              tag: "Pure",
              _1: {
                tag: "Right",
                _1: mappedValue
              }
            })
          };
        }
      },
      _2: (caughtError) => {
        return {
          tag: "Run",
          _1: () => {
            return composeOuter({
              tag: "Left",
              _1: caughtError
            })(environment);
          }
        };
      }
    };
  };
}
export function async(register) {
  return (environment) => {
    return {
      tag: "Async",
      _1: ($runtime$1) => {
        return (callback) => {
          const $action = register(callback);
          return () => {
            const canceler = $action();
            return Iris_Effect_Fiber.deferStep(($unit) => canceler(environment));
          };
        };
      }
    };
  };
}
export function fork(program) {
  return (environment) => ({
    tag: "Fork",
    _1: Iris_Effect_Fiber.deferStep(($unit) => program(environment)),
    _2: Control_Category.identity(Control_Category.categoryFn)
  });
}
export function supervise(program) {
  return (environment) => ({
    tag: "Supervise",
    _1: Iris_Effect_Fiber.deferStep(($unit) => program(environment))
  });
}
export function join(fiber) {
  return ($environment) => Iris_Effect_Fiber.bindStep(awaitStep(fiber))(exitStep);
}
export function fromExit(exit) {
  return ($environment) => exitStep(exit);
}
function exitStep(section898) {
  if (section898.tag === "Succeeded") {
    return {
      tag: "Pure",
      _1: section898._1
    };
  }
  if (section898.tag === "Failed") {
    return {
      tag: "Throw",
      _1: section898._1
    };
  }
  if (section898 === "Cancelled") {
    return "Cancel";
  }
  if (section898.tag === "Died") {
    return {
      tag: "Sync",
      _1: Effect_Exception.throwException(section898._1)
    };
  }
  throw $runtime.patternFailure();
}
function $await(fiber) {
  return ($environment) => awaitStep(fiber);
}
function awaitStep(fiber) {
  return Iris_Effect_Fiber.bindStep({
    tag: "Async",
    _1: ($runtime$1) => {
      return (callback) => {
        const $action = Iris_Effect_Fiber.watchFiber(fiber)((composeArgument) => callback({
          tag: "Right",
          _1: composeArgument
        }));
        return () => {
          const cancel = $action();
          return {
            tag: "Sync",
            _1: cancel
          };
        };
      };
    }
  })(Iris_Effect_Fiber.Sync);
}
export function kill(fiber) {
  return ($environment) => Iris_Effect_Fiber.killStep(fiber);
}
export function bracket(acquire) {
  return (release) => {
    return bracketExit(acquire)((resource) => ($exit) => release(resource));
  };
}
export function bracketExit(acquire) {
  return (release) => {
    return (use) => {
      return (environment) => {
        const releaseStep = (exit) => {
          return (resource) => {
            return release(resource)(exit)(environment);
          };
        };
        const killed = releaseStep("Cancelled");
        return {
          tag: "Bracket",
          _1: acquire(environment),
          _2: {
            killed,
            failed: (composeArgument) => releaseStep({
              tag: "Failed",
              _1: composeArgument
            }),
            died: (composeArgument$1) => releaseStep({
              tag: "Died",
              _1: composeArgument$1
            }),
            completed: (composeArgument$2) => releaseStep({
              tag: "Succeeded",
              _1: composeArgument$2
            })
          },
          _3: (composeArgument$3) => use(composeArgument$3)(environment)
        };
      };
    };
  };
}
function $finally(release) {
  return (program) => {
    return bracket((environment) => ({
      tag: "Pure",
      _1: Data_Unit.unit
    }))(($unit) => release)(($unit$1) => program);
  };
}
export function run(program) {
  return (callback) => {
    return () => {
      const runtime = Iris_Effect_Fiber.newRuntime();
      const $action = Iris_Effect_Fiber.makeFiber(runtime)(Iris_Effect_Fiber.deferStep(($unit) => program(Iris_Effect_Environment.none)));
      const fiber = $action();
      const $action$1 = Iris_Effect_Fiber.joinFiber(fiber)(callback);
      $action$1();
      return fiber;
    };
  };
}
export function launch($record) {
  const onUncaught = $record.onUncaught;
  return (program) => {
    return () => {
      const runtime = Iris_Effect_Fiber.newRuntime();
      const $action = Iris_Effect_Fiber.makeFiber(runtime)(Iris_Effect_Fiber.deferStep(($unit) => program(Iris_Effect_Environment.none)));
      const fiber = $action();
      const $action$1 = Iris_Effect_Fiber.launchFiber(fiber)(onUncaught);
      $action$1();
      return fiber;
    };
  };
}
function deferred(environment) {
  return (program) => {
    return Iris_Effect_Fiber.deferStep(($unit) => program(environment));
  };
}
function isSucceeded(section2016) {
  if (section2016.tag === "Succeeded") {
    return true;
  }
  return false;
}
export const functorEff = { map: ($function) => (program) => (environment) => Iris_Effect_Fiber.mapStep($function)(Iris_Effect_Fiber.deferStep(($unit) => program(environment))) };
export const applyEff = {
  Functor0: () => functorEff,
  apply: ($function) => (argument) => (environment) => ({
    tag: "Bind",
    _1: Iris_Effect_Fiber.deferStep(($unit) => $function(environment)),
    _2: (apply) => Iris_Effect_Fiber.mapStep(apply)(Iris_Effect_Fiber.deferStep(($unit$1) => argument(environment)))
  })
};
export const applicativeEff = {
  Apply0: () => applyEff,
  pure: (value) => ($environment) => ({
    tag: "Pure",
    _1: value
  })
};
export const bindEff = {
  Apply0: () => applyEff,
  bind: (program) => (continuation) => (environment) => ({
    tag: "Bind",
    _1: Iris_Effect_Fiber.deferStep(($unit) => program(environment)),
    _2: (value) => continuation(value)(environment)
  })
};
export const monadEff = {
  Applicative0: () => applicativeEff,
  Bind1: () => bindEff
};
export const functorParEff = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (program) => {
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: program(environment),
              _2: (mappedValue) => ({
                tag: "Pure",
                _1: $function(mappedValue)
              })
            };
          }
        };
      };
    };
  } };
})();
export const applyParEff = /* @__PURE__ */ (() => {
  return {
    Functor0: () => functorParEff,
    apply: ($function) => {
      return (argument) => {
        const effArgument = fork($function);
        const $result = (environment) => {
          return {
            tag: "Run",
            _1: () => {
              return {
                tag: "Bind",
                _1: effArgument(environment),
                _2: (left) => {
                  return {
                    tag: "Run",
                    _1: () => {
                      const effArgument$1 = fork(argument);
                      return {
                        tag: "Bind",
                        _1: effArgument$1(environment),
                        _2: (right) => {
                          return {
                            tag: "Run",
                            _1: () => {
                              const effArgument$2 = async((resume) => {
                                return () => {
                                  let pending = 2 | 0;
                                  const settle = (succeeded) => {
                                    if (succeeded) {
                                      return () => {
                                        let remaining;
                                        const section1763 = pending;
                                        const $value = section1763 - (1 | 0) | 0;
                                        remaining = pending = $value;
                                        const $condition = remaining === (0 | 0);
                                        const $action = resume({
                                          tag: "Right",
                                          _1: Data_Unit.unit
                                        });
                                        if ($condition) {
                                          $action();
                                        }
                                        return Data_Unit.unit;
                                      };
                                    } else {
                                      return resume({
                                        tag: "Right",
                                        _1: Data_Unit.unit
                                      });
                                    }
                                  };
                                  const $action$1 = Iris_Effect_Fiber.joinFiber(left)((composeArgument) => settle(isSucceeded(composeArgument)));
                                  const detachLeft = $action$1();
                                  const $action$2 = Iris_Effect_Fiber.joinFiber(right)((composeArgument$1) => settle(isSucceeded(composeArgument$1)));
                                  const detachRight = $action$2();
                                  const effArgument$3 = () => {
                                    detachLeft();
                                    return detachRight();
                                  };
                                  return (environment$1) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const value = effArgument$3();
                                        return {
                                          tag: "Pure",
                                          _1: value
                                        };
                                      }
                                    };
                                  };
                                };
                              });
                              return {
                                tag: "Bind",
                                _1: effArgument$2(environment),
                                _2: ($unit) => {
                                  return {
                                    tag: "Run",
                                    _1: () => {
                                      const effArgument$4 = ($environment) => {
                                        return Iris_Effect_Fiber.killStep(left);
                                      };
                                      return {
                                        tag: "Bind",
                                        _1: effArgument$4(environment),
                                        _2: ($unit$1) => {
                                          return {
                                            tag: "Run",
                                            _1: () => {
                                              const effArgument$5 = ($environment$1) => {
                                                return Iris_Effect_Fiber.killStep(right);
                                              };
                                              return {
                                                tag: "Bind",
                                                _1: effArgument$5(environment),
                                                _2: ($unit$2) => {
                                                  return {
                                                    tag: "Run",
                                                    _1: () => {
                                                      const effArgument$6 = $await(left);
                                                      return {
                                                        tag: "Bind",
                                                        _1: effArgument$6(environment),
                                                        _2: (leftExit) => {
                                                          return {
                                                            tag: "Run",
                                                            _1: () => {
                                                              const effArgument$7 = $await(right);
                                                              return {
                                                                tag: "Bind",
                                                                _1: effArgument$7(environment),
                                                                _2: (rightExit) => {
                                                                  return {
                                                                    tag: "Run",
                                                                    _1: () => {
                                                                      const effArgument$8 = fromExit(leftExit);
                                                                      const effArgument$9 = fromExit(rightExit);
                                                                      const leftFirst = (environment$2) => {
                                                                        return {
                                                                          tag: "Run",
                                                                          _1: () => {
                                                                            return {
                                                                              tag: "Bind",
                                                                              _1: effArgument$8(environment$2),
                                                                              _2: (appliedFunction) => ({
                                                                                tag: "Bind",
                                                                                _1: effArgument$9(environment$2),
                                                                                _2: (appliedArgument) => ({
                                                                                  tag: "Pure",
                                                                                  _1: appliedFunction(appliedArgument)
                                                                                })
                                                                              })
                                                                            };
                                                                          }
                                                                        };
                                                                      };
                                                                      const effArgument$10 = fromExit(rightExit);
                                                                      const effArgument$11 = fromExit(leftExit);
                                                                      const rightFirst = (environment$3) => {
                                                                        return {
                                                                          tag: "Run",
                                                                          _1: () => {
                                                                            return {
                                                                              tag: "Bind",
                                                                              _1: effArgument$10(environment$3),
                                                                              _2: (mappedValue) => {
                                                                                return {
                                                                                  tag: "Run",
                                                                                  _1: () => {
                                                                                    return {
                                                                                      tag: "Bind",
                                                                                      _1: effArgument$11(environment$3),
                                                                                      _2: (appliedArgument$1) => ({
                                                                                        tag: "Pure",
                                                                                        _1: appliedArgument$1(mappedValue)
                                                                                      })
                                                                                    };
                                                                                  }
                                                                                };
                                                                              }
                                                                            };
                                                                          }
                                                                        };
                                                                      };
                                                                      if (leftExit.tag === "Died") {
                                                                        return leftFirst(environment);
                                                                      }
                                                                      if (rightExit.tag === "Died") {
                                                                        return rightFirst(environment);
                                                                      }
                                                                      if (leftExit.tag === "Failed") {
                                                                        return leftFirst(environment);
                                                                      }
                                                                      if (rightExit.tag === "Failed") {
                                                                        return rightFirst(environment);
                                                                      }
                                                                      return leftFirst(environment);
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
        return supervise($result);
      };
    }
  };
})();
export const applicativeParEff = {
  Apply0: () => applyParEff,
  pure: (value) => (environment) => ({
    tag: "Pure",
    _1: value
  })
};
export const parallelEff = {
  Apply0: () => applyEff,
  Apply1: () => applyParEff,
  parallel: (value) => value,
  sequential: (program) => program
};
export { $catch as "catch" };
export { $await as "await" };
export { $finally as "finally" };
