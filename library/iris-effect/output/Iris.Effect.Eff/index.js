import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
function toStep(environment) {
  return (program) => {
    return program(environment);
  };
}
export function liftEffect(effect) {
  return ($record) => ({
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
    return ($record) => program(environment);
  };
}
export function fail(error) {
  return ($record) => ({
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
                  const effArgument = /* @__PURE__ */ $function(caughtError);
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
  const composeOuter = /* @__PURE__ */ Control_Applicative.pure(applicativeEff);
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
            return /* @__PURE__ */ composeOuter({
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
      _1: (callback) => {
        const $action = register(callback);
        return () => {
          const canceler = $action();
          return deferred(environment)(canceler);
        };
      }
    };
  };
}
export function fork(program) {
  return (environment) => Iris_Effect_Fiber.forkStep(deferred(environment)(program))(/* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn));
}
export function join(fiber) {
  return ($record) => {
    return Iris_Effect_Fiber.bindStep(awaitStep(fiber))((section549) => {
      if (section549.tag === "Succeeded") {
        const { _1: value } = section549;
        return {
          tag: "Pure",
          _1: value
        };
      }
      if (section549.tag === "Failed") {
        const { _1: error } = section549;
        return {
          tag: "Throw",
          _1: error
        };
      }
      if (section549.tag === "Died") {
        const { _1: defect } = section549;
        return {
          tag: "Sync",
          _1: Effect_Exception.throwException(defect)
        };
      }
      throw new Error("Pattern match failure");
    });
  };
}
function $await(fiber) {
  return ($record) => awaitStep(fiber);
}
function awaitStep(fiber) {
  return {
    tag: "Async",
    _1: (callback) => {
      const $action = Iris_Effect_Fiber.joinFiber(fiber)((exit) => callback({
        tag: "Right",
        _1: exit
      }));
      return () => {
        const cancel = $action();
        return {
          tag: "Sync",
          _1: cancel
        };
      };
    }
  };
}
export function kill(error) {
  return (fiber) => {
    return ($record) => {
      return {
        tag: "Async",
        _1: (callback) => {
          const $action = Iris_Effect_Fiber.killFiber(error)(fiber)(callback({
            tag: "Right",
            _1: Data_Unit.unit
          }));
          return () => {
            const cancel = $action();
            return {
              tag: "Sync",
              _1: cancel
            };
          };
        }
      };
    };
  };
}
export function bracket(acquire) {
  return (release) => {
    return (use) => {
      return (environment) => {
        const releaseStep = (resource) => {
          return toStep(environment)(release(resource));
        };
        const $function = Iris_Effect_Fiber.bracketStep(toStep(environment)(acquire))({
          killed: releaseStep,
          failed: ($error) => releaseStep,
          died: ($error$1) => releaseStep,
          completed: ($value) => releaseStep
        });
        const composeOuter = toStep(environment);
        const $result = (composeArgument) => /* @__PURE__ */ composeOuter(/* @__PURE__ */ use(composeArgument));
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
export function run(environment) {
  return (program) => {
    return (callback) => {
      const $action = Iris_Effect_Fiber.newRuntime;
      return () => {
        const runtime = $action();
        const $action$1 = Iris_Effect_Fiber.makeFiber(runtime)(deferred(environment)(program));
        const fiber = $action$1();
        const $action$2 = Iris_Effect_Fiber.joinFiber(fiber)(callback);
        const $effect = $action$2();
        return fiber;
      };
    };
  };
}
export function launch($record) {
  const onUncaught = $record.onUncaught;
  return (environment) => {
    return (program) => {
      return run(environment)(program)((section1029) => {
        if (section1029.tag === "Succeeded") {
          const $value = Data_Unit.unit;
          return () => {
            return $value;
          };
        }
        if (section1029.tag === "Failed") {
          const { _1: error } = section1029;
          return onUncaught(error);
        }
        if (section1029.tag === "Died") {
          const { _1: defect } = section1029;
          return Effect_Exception.throwException(defect);
        }
        throw new Error("Pattern match failure");
      });
    };
  };
}
function deferred(environment) {
  return (program) => {
    return Iris_Effect_Fiber.deferStep(($unit) => program(environment));
  };
}
export const functorEff = { map: ($function) => (program) => (environment) => Iris_Effect_Fiber.mapStep($function)(deferred(environment)(program)) };
export const applyEff = {
  Functor0: () => functorEff,
  apply: ($function) => (argument) => (environment) => Iris_Effect_Fiber.bindStep(deferred(environment)($function))((apply) => Iris_Effect_Fiber.mapStep(apply)(deferred(environment)(argument)))
};
export const applicativeEff = {
  Apply0: () => applyEff,
  pure: (value) => ($record) => ({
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
export { $catch as "catch" };
export { $await as "await" };
export { $finally as "finally" };
