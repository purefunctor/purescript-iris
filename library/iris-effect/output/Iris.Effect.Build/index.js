import * as Control_Alt from "../Control.Alt/index.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
import * as Iris_Unique from "../Iris.Unique/index.js";
import * as $foreign from "./foreign.js";
export function lift(action) {
  return (scope) => {
    const effArgument = admit(scope);
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment),
            _2: (firstValue) => ({
              tag: "Bind",
              _1: action(environment),
              _2: (secondValue) => ({
                tag: "Pure",
                _1: secondValue
              })
            })
          };
        }
      };
    };
  };
}
export function liftEffect(composeArgument) {
  return /* @__PURE__ */ lift((environment) => {
    return {
      tag: "Run",
      _1: () => {
        const value = composeArgument();
        return {
          tag: "Pure",
          _1: value
        };
      }
    };
  });
}
function admit(scope) {
  const $reference = scope.failure;
  const effArgument = () => {
    return $reference.value;
  };
  const effArgument$1 = Data_Maybe.fromMaybe((environment) => ({
    tag: "Pure",
    _1: Data_Unit.unit
  }));
  return (environment$1) => {
    return {
      tag: "Run",
      _1: () => {
        const bindValue = effArgument();
        return effArgument$1(bindValue)(environment$1);
      }
    };
  };
}
function $protected(action) {
  return Iris_Effect_Eff.bracket(action)(($value) => (environment) => ({
    tag: "Pure",
    _1: Data_Unit.unit
  }))(/* @__PURE__ */ Control_Applicative.pure(Iris_Effect_Eff.applicativeEff));
}
export function resource(open) {
  return (close) => {
    return (scope) => {
      const effArgument = admit(scope);
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: effArgument(environment),
              _2: ($unit) => {
                return $protected((environment$1) => {
                  return {
                    tag: "Run",
                    _1: () => {
                      return {
                        tag: "Bind",
                        _1: open(environment$1),
                        _2: (value) => {
                          return {
                            tag: "Run",
                            _1: () => {
                              const modifyReference = scope.releases;
                              const effArgument$1 = () => {
                                const rest = modifyReference.value;
                                const $value = Iris_Effect_Eff.finally(rest)((environment$2) => {
                                  return {
                                    tag: "Run",
                                    _1: () => {
                                      const $unit$1 = Data_Unit.unit;
                                      return close(value)(environment$2);
                                    }
                                  };
                                });
                                modifyReference.value = $value;
                                return Data_Unit.unit;
                              };
                              const $unit$2 = effArgument$1();
                              return {
                                tag: "Pure",
                                _1: value
                              };
                            }
                          };
                        }
                      };
                    }
                  };
                })(environment);
              }
            };
          }
        };
      };
    };
  };
}
export function shared(uniqueValueDict) {
  return sharedKeyed(/* @__PURE__ */ Iris_Unique.unique(uniqueValueDict));
}
export function memoize(recipe) {
  return /* @__PURE__ */ bindBuildServicesErrorDictBind(liftEffect(newKey))((key) => /* @__PURE__ */ applicativeBuildServicesErrorDictPure(sharedKeyed(key)(recipe)));
}
export function sharedKeyed(key) {
  return (build) => {
    return (scope) => {
      const effArgument = lookup(scope.cache)(key)(Data_Maybe.Just)("Nothing");
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            const cached = effArgument();
            if (cached.tag === "Just") {
              const { _1: fiber } = cached;
              return Iris_Effect_Eff.join(fiber)(environment);
            }
            if (cached === "Nothing") {
              const effArgument$1 = start(scope)(remember(scope.cache)(key))(build(scope));
              return {
                tag: "Bind",
                _1: effArgument$1(environment),
                _2: (bindValue) => Iris_Effect_Eff.join(bindValue)(environment)
              };
            }
            throw new Error("Pattern match failure");
          }
        };
      };
    };
  };
}
export function fresh(build) {
  return (scope) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const cache = newCache();
          return build({
            ...scope,
            cache
          })(environment);
        }
      };
    };
  };
}
export function provide(dependencies) {
  return (make) => {
    return /* @__PURE__ */ bindBuildServicesErrorDictBind(dependencies)((services) => {
      return lift((environment) => {
        return {
          tag: "Run",
          _1: () => {
            return make(services);
          }
        };
      });
    });
  };
}
export function run(build) {
  return (action) => {
    const effArgument = () => {
      const cache = newCache();
      const $value = (environment) => ({
        tag: "Pure",
        _1: Data_Unit.unit
      });
      const releases = { value: $value };
      const failure = { value: "Nothing" };
      const defect = { value: "Nothing" };
      return {
        cache,
        releases,
        failure,
        defect
      };
    };
    const allocate = (environment$1) => {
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
    return Iris_Effect_Eff.bracket(allocate)((scope) => {
      const $reference = scope.releases;
      const effArgument$1 = () => {
        return $reference.value;
      };
      return (environment$2) => {
        return {
          tag: "Run",
          _1: () => {
            const cleanup = effArgument$1();
            const $reference$1 = scope.defect;
            const effArgument$2 = () => {
              return $reference$1.value;
            };
            const defect$1 = effArgument$2();
            if (defect$1 === "Nothing") {
              return cleanup(environment$2);
            }
            if (defect$1.tag === "Just") {
              const { _1: error } = defect$1;
              const $function = Iris_Effect_Eff.finally(cleanup);
              const effArgument$3 = Effect_Exception.throwException(error);
              const $result = (environment$3) => {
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
              return $function($result)(environment$2);
            }
            throw new Error("Pattern match failure");
          }
        };
      };
    })((scope$1) => {
      const $function$1 = Iris_Effect_Eff.supervise;
      const effArgument$4 = build(scope$1);
      const $result$1 = (environment$4) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: effArgument$4(environment$4),
              _2: (services) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const effArgument$5 = admit(scope$1);
                    return {
                      tag: "Bind",
                      _1: effArgument$5(environment$4),
                      _2: ($unit) => action(services)
                    };
                  }
                };
              }
            };
          }
        };
      };
      return $function$1($result$1);
    });
  };
}
function start(scope) {
  return (publish) => {
    return (action) => {
      const effArgument = admit(scope);
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: effArgument(environment),
              _2: ($unit) => {
                const $value = Data_Unit.unit;
                const $value$1 = () => {
                  return $value;
                };
                const effArgument$1 = () => {
                  return { value: $value$1 };
                };
                const $result = (environment$1) => {
                  return {
                    tag: "Run",
                    _1: () => {
                      const gate = effArgument$1();
                      const $function = Iris_Effect_Eff.fork;
                      const effArgument$3 = Iris_Effect_Eff.async((resume) => {
                        const $value$2 = resume({
                          tag: "Right",
                          _1: Data_Unit.unit
                        });
                        return () => {
                          gate.value = $value$2;
                          return (environment$2) => ({
                            tag: "Pure",
                            _1: Data_Unit.unit
                          });
                        };
                      });
                      const $result$1 = (environment$3) => {
                        return {
                          tag: "Run",
                          _1: () => {
                            return {
                              tag: "Bind",
                              _1: effArgument$3(environment$3),
                              _2: ($unit$1) => {
                                return {
                                  tag: "Run",
                                  _1: () => {
                                    const effArgument$4 = admit(scope);
                                    return {
                                      tag: "Bind",
                                      _1: effArgument$4(environment$3),
                                      _2: ($unit$2) => action(environment$3)
                                    };
                                  }
                                };
                              }
                            };
                          }
                        };
                      };
                      const effArgument$2 = $function($result$1);
                      return {
                        tag: "Bind",
                        _1: effArgument$2(environment$1),
                        _2: (fiber) => {
                          return {
                            tag: "Run",
                            _1: () => {
                              const $action = Iris_Effect_Fiber.joinFiber(fiber)((exit) => {
                                if (exit.tag === "Succeeded") {
                                  const $value$3 = Data_Unit.unit;
                                  return () => {
                                    return $value$3;
                                  };
                                }
                                const modifyReference = scope.failure;
                                const $result$2 = () => {
                                  const section1088 = modifyReference.value;
                                  const $value$4 = /* @__PURE__ */ altMaybeDictAlt(section1088)({
                                    tag: "Just",
                                    _1: /* @__PURE__ */ Data_Functor.void(Iris_Effect_Eff.functorEff)(Iris_Effect_Eff.join(fiber))
                                  });
                                  modifyReference.value = $value$4;
                                  return Data_Unit.unit;
                                };
                                return () => {
                                  const $unit$3 = $result$2();
                                  if (exit.tag === "Died") {
                                    const { _1: error } = exit;
                                    const modifyReference$1 = scope.defect;
                                    const section1125 = modifyReference$1.value;
                                    const $value$5 = /* @__PURE__ */ altMaybeDictAlt(section1125)({
                                      tag: "Just",
                                      _1: error
                                    });
                                    modifyReference$1.value = $value$5;
                                    return Data_Unit.unit;
                                  }
                                  return Data_Unit.unit;
                                };
                              });
                              const effArgument$5 = () => {
                                const $effect = $action();
                                const $action$1 = publish(fiber);
                                const $unit$4 = $action$1();
                                const $function$1 = Control_Bind.join(Effect.bindEffect);
                                return (/* @__PURE__ */ $function$1(() => {
                                  return gate.value;
                                }))();
                              };
                              const $unit$5 = effArgument$5();
                              return {
                                tag: "Pure",
                                _1: fiber
                              };
                            }
                          };
                        }
                      };
                    }
                  };
                };
                return $protected($result)(environment);
              }
            };
          }
        };
      };
    };
  };
}
const newCache = $foreign["newCache"];
const newKey = $foreign["newKey"];
const lookup = $foreign["lookup"];
const remember = $foreign["remember"];
export const functorBuild = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (build) => {
      return (scope) => {
        const effArgument = build(scope);
        return (environment) => {
          return {
            tag: "Run",
            _1: () => {
              return {
                tag: "Bind",
                _1: effArgument(environment),
                _2: (mappedValue) => ({
                  tag: "Pure",
                  _1: $function(mappedValue)
                })
              };
            }
          };
        };
      };
    };
  } };
})();
export const applyBuild = /* @__PURE__ */ (() => {
  return {
    Functor0: () => functorBuild,
    apply: (left) => {
      return (right) => {
        return (scope) => {
          const effArgument = left(scope);
          const effArgument$1 = right(scope);
          return (environment) => {
            return {
              tag: "Run",
              _1: () => {
                return {
                  tag: "Bind",
                  _1: effArgument(environment),
                  _2: (appliedFunction) => ({
                    tag: "Bind",
                    _1: effArgument$1(environment),
                    _2: (appliedArgument) => ({
                      tag: "Pure",
                      _1: appliedFunction(appliedArgument)
                    })
                  })
                };
              }
            };
          };
        };
      };
    }
  };
})();
export const bindBuild = /* @__PURE__ */ (() => {
  return {
    Apply0: () => applyBuild,
    bind: (build) => {
      return (next) => {
        return (scope) => {
          const effArgument = build(scope);
          return (environment) => {
            return {
              tag: "Run",
              _1: () => {
                return {
                  tag: "Bind",
                  _1: effArgument(environment),
                  _2: (value) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const $scrutinee = next(value);
                        const $continue = $scrutinee;
                        return $continue(scope)(environment);
                      }
                    };
                  }
                };
              }
            };
          };
        };
      };
    }
  };
})();
const bindBuildServicesErrorDictBind = /* @__PURE__ */ Control_Bind.bind(bindBuild);
export const applicativeBuild = {
  Apply0: () => applyBuild,
  pure: (value) => ($scope) => (environment) => ({
    tag: "Pure",
    _1: value
  })
};
const applicativeBuildServicesErrorDictPure = /* @__PURE__ */ Control_Applicative.pure(applicativeBuild);
const altMaybeDictAlt = /* @__PURE__ */ Control_Alt.alt(Data_Maybe.altMaybe);
export const monadBuild = {
  Applicative0: () => applicativeBuild,
  Bind1: () => bindBuild
};
export const functorParBuild = { map: ($function) => (build) => /* @__PURE__ */ Data_Functor.map(functorBuild)($function)(build) };
export const applyParBuild = /* @__PURE__ */ (() => {
  return {
    Functor0: () => functorParBuild,
    apply: (left) => {
      return (right) => {
        return ((value) => value)((scope) => {
          const effArgument = start(scope)(($fiber) => {
            const $value = Data_Unit.unit;
            return () => {
              return $value;
            };
          })(left(scope));
          return (environment) => {
            return {
              tag: "Run",
              _1: () => {
                return {
                  tag: "Bind",
                  _1: effArgument(environment),
                  _2: ($function) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$1 = start(scope)(($fiber$1) => {
                          const $value$1 = Data_Unit.unit;
                          return () => {
                            return $value$1;
                          };
                        })(right(scope));
                        return {
                          tag: "Bind",
                          _1: effArgument$1(environment),
                          _2: (argument) => {
                            return {
                              tag: "Run",
                              _1: () => {
                                const effArgument$2 = Iris_Effect_Eff.async((resume) => {
                                  const ready = resume({
                                    tag: "Right",
                                    _1: Data_Unit.unit
                                  });
                                  const $action = Iris_Effect_Fiber.joinFiber($function)(($exit) => ready);
                                  return () => {
                                    const detachLeft = $action();
                                    const $action$1 = Iris_Effect_Fiber.joinFiber(argument)(($exit$1) => ready);
                                    const detachRight = $action$1();
                                    const effArgument$3 = /* @__PURE__ */ Control_Apply.applySecond(Effect.applyEffect)(detachLeft)(detachRight);
                                    return (environment$1) => {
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
                                return {
                                  tag: "Bind",
                                  _1: effArgument$2(environment),
                                  _2: ($unit) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const effArgument$4 = admit(scope);
                                        return {
                                          tag: "Bind",
                                          _1: effArgument$4(environment),
                                          _2: ($unit$1) => {
                                            return {
                                              tag: "Run",
                                              _1: () => {
                                                const effArgument$5 = Iris_Effect_Eff.join($function);
                                                const effArgument$6 = Iris_Effect_Eff.join(argument);
                                                return {
                                                  tag: "Bind",
                                                  _1: effArgument$5(environment),
                                                  _2: (appliedFunction) => ({
                                                    tag: "Bind",
                                                    _1: effArgument$6(environment),
                                                    _2: (appliedArgument) => ({
                                                      tag: "Pure",
                                                      _1: appliedFunction(appliedArgument)
                                                    })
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
          };
        });
      };
    }
  };
})();
export const applicativeParBuild = {
  Apply0: () => applyParBuild,
  pure: (value) => /* @__PURE__ */ applicativeBuildServicesErrorDictPure(value)
};
export const parallelBuild = {
  Apply0: () => applyBuild,
  Apply1: () => applyParBuild,
  parallel: (value) => value,
  sequential: (build) => build
};
