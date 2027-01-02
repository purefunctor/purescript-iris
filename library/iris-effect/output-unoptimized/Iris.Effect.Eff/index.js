import * as $runtime from "../runtime.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Data_Boolean from "../Data.Boolean/index.js";
import * as Data_Newtype from "../Data.Newtype/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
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
            const environment$1 = environment;
            const environment$2 = environment$1;
            const mappedValue = hasServiceServicesDict.getService(environment$2);
            const environment$3 = effArgument(mappedValue);
            return action(environment$3);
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
          const environment$1 = environment;
          const composeArgument = hasServiceServicesDict.getService(environment$1);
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
    return (environment) => Iris_Effect_Fiber.catchStep(program(environment))((error) => toStep(environment)(handler(error)));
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
                  const composeArgument = caughtError;
                  const effArgument = $function(composeArgument);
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
          const environment$1 = environment;
          return {
            tag: "Bind",
            _1: program(environment$1),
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
            const composeArgument = caughtError;
            return composeOuter({
              tag: "Left",
              _1: composeArgument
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
            return deferred(environment)(canceler);
          };
        };
      }
    };
  };
}
export function fork(program) {
  return (environment) => Iris_Effect_Fiber.forkStep(deferred(environment)(program))(Control_Category.identity(Control_Category.categoryFn));
}
export function supervise(program) {
  return (environment) => ({
    tag: "Supervise",
    _1: deferred(environment)(program)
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
  const wait = {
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
  };
  return Iris_Effect_Fiber.bindStep(wait)(Iris_Effect_Fiber.Sync);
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
            return toStep(environment)(release(resource)(exit));
          };
        };
        const conditions = {
          killed: releaseStep("Cancelled"),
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
        };
        const $function = Iris_Effect_Fiber.bracketStep(toStep(environment)(acquire))(conditions);
        const composeOuter = toStep(environment);
        const $result = (composeArgument$3) => composeOuter(use(composeArgument$3));
        return $function($result);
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
      const $action = Iris_Effect_Fiber.makeFiber(runtime)(deferred(Iris_Effect_Environment.none)(program));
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
      const $action = Iris_Effect_Fiber.makeFiber(runtime)(deferred(Iris_Effect_Environment.none)(program));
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
export const expand = /* @__PURE__ */ provide(Iris_Effect_Environment.none);
export const functorEff = { map: ($function) => (program) => (environment) => Iris_Effect_Fiber.mapStep($function)(deferred(environment)(program)) };
export const applyEff = {
  Functor0: () => functorEff,
  apply: ($function) => (argument) => (environment) => Iris_Effect_Fiber.bindStep(deferred(environment)($function))((apply) => Iris_Effect_Fiber.mapStep(apply)(deferred(environment)(argument)))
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
  bind: (program) => (continuation) => (environment) => Iris_Effect_Fiber.bindStep(deferred(environment)(program))((value) => toStep(environment)(continuation(value)))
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
        const $function$1 = (value) => value;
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
                      const environment$1 = environment;
                      return {
                        tag: "Bind",
                        _1: effArgument$1(environment$1),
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
                                    }
                                    if (Data_Boolean.otherwise) {
                                      return resume({
                                        tag: "Right",
                                        _1: Data_Unit.unit
                                      });
                                    }
                                    throw $runtime.patternFailure();
                                  };
                                  const $action$1 = Iris_Effect_Fiber.joinFiber(left)((composeArgument) => settle(isSucceeded(composeArgument)));
                                  const detachLeft = $action$1();
                                  const $action$2 = Iris_Effect_Fiber.joinFiber(right)((composeArgument$1) => settle(isSucceeded(composeArgument$1)));
                                  const detachRight = $action$2();
                                  const effArgument$3 = Control_Apply.applySecond(Effect.applyEffect)(detachLeft)(detachRight);
                                  return (environment$2) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const value$1 = effArgument$3();
                                        return {
                                          tag: "Pure",
                                          _1: value$1
                                        };
                                      }
                                    };
                                  };
                                };
                              });
                              const environment$3 = environment$1;
                              return {
                                tag: "Bind",
                                _1: effArgument$2(environment$3),
                                _2: ($unit) => {
                                  return {
                                    tag: "Run",
                                    _1: () => {
                                      const effArgument$4 = kill(left);
                                      const environment$4 = environment$3;
                                      return {
                                        tag: "Bind",
                                        _1: effArgument$4(environment$4),
                                        _2: ($unit$1) => {
                                          return {
                                            tag: "Run",
                                            _1: () => {
                                              const effArgument$5 = kill(right);
                                              const environment$5 = environment$4;
                                              return {
                                                tag: "Bind",
                                                _1: effArgument$5(environment$5),
                                                _2: ($unit$2) => {
                                                  return {
                                                    tag: "Run",
                                                    _1: () => {
                                                      const effArgument$6 = $await(left);
                                                      const environment$6 = environment$5;
                                                      return {
                                                        tag: "Bind",
                                                        _1: effArgument$6(environment$6),
                                                        _2: (leftExit) => {
                                                          return {
                                                            tag: "Run",
                                                            _1: () => {
                                                              const effArgument$7 = $await(right);
                                                              const environment$7 = environment$6;
                                                              return {
                                                                tag: "Bind",
                                                                _1: effArgument$7(environment$7),
                                                                _2: (rightExit) => {
                                                                  return {
                                                                    tag: "Run",
                                                                    _1: () => {
                                                                      const effArgument$8 = fromExit(leftExit);
                                                                      const effArgument$9 = fromExit(rightExit);
                                                                      const leftFirst = (environment$8) => {
                                                                        return {
                                                                          tag: "Run",
                                                                          _1: () => {
                                                                            return {
                                                                              tag: "Bind",
                                                                              _1: effArgument$8(environment$8),
                                                                              _2: (appliedFunction) => ({
                                                                                tag: "Bind",
                                                                                _1: effArgument$9(environment$8),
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
                                                                      const rightFirst = (environment$9) => {
                                                                        return {
                                                                          tag: "Run",
                                                                          _1: () => {
                                                                            const environment$10 = environment$9;
                                                                            return {
                                                                              tag: "Bind",
                                                                              _1: effArgument$10(environment$10),
                                                                              _2: (mappedValue) => {
                                                                                return {
                                                                                  tag: "Run",
                                                                                  _1: () => {
                                                                                    const appliedFunction$1 = ((value$2) => (apply) => apply(value$2))(mappedValue);
                                                                                    return {
                                                                                      tag: "Bind",
                                                                                      _1: effArgument$11(environment$9),
                                                                                      _2: (appliedArgument$1) => ({
                                                                                        tag: "Pure",
                                                                                        _1: appliedFunction$1(appliedArgument$1)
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
                                                                        return leftFirst(environment$7);
                                                                      }
                                                                      if (rightExit.tag === "Died") {
                                                                        return rightFirst(environment$7);
                                                                      }
                                                                      if (leftExit.tag === "Failed") {
                                                                        return leftFirst(environment$7);
                                                                      }
                                                                      if (rightExit.tag === "Failed") {
                                                                        return rightFirst(environment$7);
                                                                      }
                                                                      return leftFirst(environment$7);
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
        return $function$1(supervise($result));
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
