import * as $runtime from "../runtime.js";
import * as Data_Map_Internal from "../Data.Map.Internal/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
const Waiting = ($value0) => ($value1) => ({
  tag: "Waiting",
  _1: $value0,
  _2: $value1
});
const Ready = ($value0) => ({
  tag: "Ready",
  _1: $value0
});
export function complete(deferred) {
  return (value) => {
    const effArgument = completeEffect(deferred)(value);
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const value$1 = effArgument();
          return {
            tag: "Pure",
            _1: value$1
          };
        }
      };
    };
  };
}
export function completeEffect(state) {
  return (value) => {
    return () => {
      const section188 = state.value;
      if (section188.tag === "Ready") {
        return false;
      }
      if (section188.tag === "Waiting") {
        const { _2: waiters } = section188;
        const $value = {
          tag: "Ready",
          _1: value
        };
        state.value = $value;
        const $value$1 = Data_Map_Internal.values(waiters);
        let pending = $value$1;
        while (true) {
          let $condition;
          const section250 = pending;
          $case: {
            if (section250 === "Nil") {
              $condition = true;
              break $case;
            }
            if (section250.tag === "Cons") {
              const { _1: resume, _2: rest } = section250;
              pending = rest;
              const $action = resume(value);
              const $unit = $action();
              $condition = false;
              break $case;
            }
            throw $runtime.patternFailure();
          }
          if ($condition) {
            break;
          }
        }
        return true;
      }
      throw $runtime.patternFailure();
    };
  };
}
function $await(state) {
  return Iris_Effect_Eff.async((callback) => {
    return () => {
      const section334 = state.value;
      if (section334.tag === "Ready") {
        const { _1: value } = section334;
        const $action = callback({
          tag: "Right",
          _1: value
        });
        const $unit = $action();
        return (environment) => ({
          tag: "Pure",
          _1: Data_Unit.unit
        });
      }
      if (section334.tag === "Waiting") {
        const { _1: next, _2: waiters } = section334;
        const $value = {
          tag: "Waiting",
          _1: next + 1,
          _2: /* @__PURE__ */ Data_Map_Internal.insert(Data_Ord.ordNumber)(next)((composeArgument) => /* @__PURE__ */ callback({
            tag: "Right",
            _1: composeArgument
          }))(waiters)
        };
        state.value = $value;
        const effArgument = () => {
          const section420 = state.value;
          let $result;
          $case: {
            if (section420.tag === "Waiting") {
              const { _1: count, _2: remaining } = section420;
              $result = {
                tag: "Waiting",
                _1: count,
                _2: /* @__PURE__ */ Data_Map_Internal.delete(Data_Ord.ordNumber)(next)(remaining)
              };
              break $case;
            }
            const ready = section420;
            $result = ready;
            break $case;
          }
          state.value = $result;
          return Data_Unit.unit;
        };
        return (environment$1) => {
          return {
            tag: "Run",
            _1: () => {
              const value$1 = effArgument();
              return {
                tag: "Pure",
                _1: value$1
              };
            }
          };
        };
      }
      throw $runtime.patternFailure();
    };
  });
}
const $new = /* @__PURE__ */ (() => {
  const $function = (value) => value;
  const $value = {
    tag: "Waiting",
    _1: 0,
    _2: Data_Map_Internal.empty
  };
  const effArgument = () => {
    return $function({ value: $value });
  };
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const value$1 = effArgument();
        return {
          tag: "Pure",
          _1: value$1
        };
      }
    };
  };
})();
export { $new as "new" };
export { $await as "await" };
