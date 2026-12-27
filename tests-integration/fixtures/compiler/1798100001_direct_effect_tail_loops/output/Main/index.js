import * as $runtime from "../runtime.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import * as $foreign from "./foreign.js";
export function countdown(counter) {
  return (n) => {
    const $tail_countdown = ($state, $argument0, $argument1) => {
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        const $scrutinee = mark("pure " + /* @__PURE__ */ Data_Show_showIntImpl($currentArgument1))($currentArgument1);
        if ($scrutinee === (0 | 0)) {
          return () => {
            return [false, $currentArgument0.value];
          };
        }
        const k = $scrutinee;
        return () => {
          let $unit;
          const section134 = $currentArgument0.value;
          const $value = section134 + k | 0;
          $currentArgument0.value = $value;
          $unit = Data_Unit.unit;
          const $tailArgument = k - (1 | 0) | 0;
          return [
            true,
            0,
            $currentArgument0,
            $tailArgument
          ];
        };
      }
    };
    const $initialStep = $tail_countdown(0, counter, n);
    return () => {
      const $result = $initialStep();
      if (!$result[0]) {
        return $result[1];
      }
      let $argument0$1 = $result[2];
      let $argument1$1 = $result[3];
      while (true) {
        const $currentArgument0$1 = $argument0$1;
        const $currentArgument1$1 = $argument1$1;
        const $scrutinee$1 = mark("pure " + /* @__PURE__ */ Data_Show_showIntImpl($currentArgument1$1))($currentArgument1$1);
        if ($scrutinee$1 === (0 | 0)) {
          return $currentArgument0$1.value;
        }
        const k$1 = $scrutinee$1;
        let $unit$1;
        const section134$1 = $currentArgument0$1.value;
        const $value$1 = section134$1 + k$1 | 0;
        $currentArgument0$1.value = $value$1;
        $unit$1 = Data_Unit.unit;
        $argument0$1 = $currentArgument0$1;
        $argument1$1 = k$1 - (1 | 0) | 0;
        continue;
      }
    };
  };
}
export function capture(store) {
  return (n) => {
    const $tail_capture = ($state, $argument0, $argument1) => {
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument1 <= (0 | 0)) {
          const $value = Data_Unit.unit;
          return () => {
            return [false, $value];
          };
        } else {
          return () => {
            let $unit;
            const section196 = $currentArgument0.value;
            const $value$1 = [...section196, ($unit$1) => $currentArgument1];
            $currentArgument0.value = $value$1;
            $unit = Data_Unit.unit;
            const $tailArgument = $currentArgument1 - (1 | 0) | 0;
            return [
              true,
              0,
              $currentArgument0,
              $tailArgument
            ];
          };
        }
      }
    };
    const $initialStep = $tail_capture(0, store, n);
    return () => {
      const $result = $initialStep();
      if (!$result[0]) {
        return $result[1];
      }
      let $argument0$1 = $result[2];
      let $argument1$1 = $result[3];
      while (true) {
        const $currentArgument0$1 = $argument0$1;
        const $currentArgument1$1 = $argument1$1;
        if ($currentArgument1$1 <= (0 | 0)) {
          return Data_Unit.unit;
        } else {
          let $unit$2;
          const section196$1 = $currentArgument0$1.value;
          const $value$2 = [...section196$1, ($unit$3) => $currentArgument1$1];
          $currentArgument0$1.value = $value$2;
          $unit$2 = Data_Unit.unit;
          $argument0$1 = $currentArgument0$1;
          $argument1$1 = $currentArgument1$1 - (1 | 0) | 0;
          continue;
        }
      }
    };
  };
}
export function swap(counter) {
  return (a) => {
    return (b) => {
      return (n) => {
        const $tail_swap = ($state, $argument0, $argument1, $argument2, $argument3) => {
          while (true) {
            const $currentArgument0 = $argument0;
            const $currentArgument1 = $argument1;
            const $currentArgument2 = $argument2;
            const $currentArgument3 = $argument3;
            if ($currentArgument3 <= (0 | 0)) {
              const $value = ($currentArgument1 * (10 | 0) | 0) + $currentArgument2 | 0;
              return () => {
                return [false, $value];
              };
            } else {
              return () => {
                let $unit;
                const section270 = $currentArgument0.value;
                const $value$1 = section270 + (1 | 0) | 0;
                $currentArgument0.value = $value$1;
                $unit = Data_Unit.unit;
                const $tailArgument = $currentArgument3 - (1 | 0) | 0;
                return [
                  true,
                  0,
                  $currentArgument0,
                  $currentArgument2,
                  $currentArgument1,
                  $tailArgument
                ];
              };
            }
          }
        };
        const $initialStep = $tail_swap(0, counter, a, b, n);
        return () => {
          const $result = $initialStep();
          if (!$result[0]) {
            return $result[1];
          }
          let $argument0$1 = $result[2];
          let $argument1$1 = $result[3];
          let $argument2$1 = $result[4];
          let $argument3$1 = $result[5];
          while (true) {
            const $currentArgument0$1 = $argument0$1;
            const $currentArgument1$1 = $argument1$1;
            const $currentArgument2$1 = $argument2$1;
            const $currentArgument3$1 = $argument3$1;
            if ($currentArgument3$1 <= (0 | 0)) {
              return ($currentArgument1$1 * (10 | 0) | 0) + $currentArgument2$1 | 0;
            } else {
              let $unit$1;
              const section270$1 = $currentArgument0$1.value;
              const $value$2 = section270$1 + (1 | 0) | 0;
              $currentArgument0$1.value = $value$2;
              $unit$1 = Data_Unit.unit;
              $argument0$1 = $currentArgument0$1;
              $argument1$1 = $currentArgument2$1;
              $argument2$1 = $currentArgument1$1;
              $argument3$1 = $currentArgument3$1 - (1 | 0) | 0;
              continue;
            }
          }
        };
      };
    };
  };
}
export function branches(counter) {
  return (n) => {
    const $tail_branches = ($state, $argument0, $argument1) => {
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        const $condition = $currentArgument1 === (5 | 0);
        const $action = Effect_Exception.throw("five");
        return () => {
          if ($condition) {
            $action();
          }
          let $unit;
          const section333 = $currentArgument0.value;
          const $value = section333 + (1 | 0) | 0;
          $currentArgument0.value = $value;
          $unit = Data_Unit.unit;
          const $scrutinee = /* @__PURE__ */ $runtime.intMod($currentArgument1, 3 | 0);
          if ($scrutinee === (0 | 0)) {
            if ($currentArgument1 === (0 | 0)) {
              return [false, $currentArgument0.value];
            } else {
              const $tailArgument = $currentArgument1 - (1 | 0) | 0;
              return [
                true,
                0,
                $currentArgument0,
                $tailArgument
              ];
            }
          }
          if ($scrutinee === (1 | 0)) {
            const next = branches($currentArgument0)($currentArgument1 - (1 | 0) | 0);
            return [false, next()];
          }
          const $tailArgument$1 = $currentArgument1 - (1 | 0) | 0;
          return [
            true,
            0,
            $currentArgument0,
            $tailArgument$1
          ];
        };
      }
    };
    const $initialStep = $tail_branches(0, counter, n);
    return () => {
      const $result = $initialStep();
      if (!$result[0]) {
        return $result[1];
      }
      let $argument0$1 = $result[2];
      let $argument1$1 = $result[3];
      while (true) {
        const $currentArgument0$1 = $argument0$1;
        const $currentArgument1$1 = $argument1$1;
        const $condition$1 = $currentArgument1$1 === (5 | 0);
        const $action$1 = Effect_Exception.throw("five");
        if ($condition$1) {
          $action$1();
        }
        let $unit$1;
        const section333$1 = $currentArgument0$1.value;
        const $value$1 = section333$1 + (1 | 0) | 0;
        $currentArgument0$1.value = $value$1;
        $unit$1 = Data_Unit.unit;
        const $scrutinee$1 = /* @__PURE__ */ $runtime.intMod($currentArgument1$1, 3 | 0);
        if ($scrutinee$1 === (0 | 0)) {
          if ($currentArgument1$1 === (0 | 0)) {
            return $currentArgument0$1.value;
          } else {
            $argument0$1 = $currentArgument0$1;
            $argument1$1 = $currentArgument1$1 - (1 | 0) | 0;
            continue;
          }
        }
        if ($scrutinee$1 === (1 | 0)) {
          const next$1 = branches($currentArgument0$1)($currentArgument1$1 - (1 | 0) | 0);
          return next$1();
        }
        $argument0$1 = $currentArgument0$1;
        $argument1$1 = $currentArgument1$1 - (1 | 0) | 0;
        continue;
      }
    };
  };
}
export function optional(counter) {
  return (m) => {
    const $tail_optional = ($state, $argument0, $argument1) => {
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument1 === "Nothing") {
          return () => {
            return [false, $currentArgument0.value];
          };
        }
        if ($currentArgument1.tag === "Just") {
          const { _1: n } = $currentArgument1;
          return () => {
            let $unit;
            const section467 = $currentArgument0.value;
            const $value = section467 + n | 0;
            $currentArgument0.value = $value;
            $unit = Data_Unit.unit;
            const $tailArgument = n <= (1 | 0) ? "Nothing" : {
              tag: "Just",
              _1: n - (1 | 0) | 0
            };
            return [
              true,
              0,
              $currentArgument0,
              $tailArgument
            ];
          };
        }
        throw $runtime.patternFailure();
      }
    };
    const $initialStep = $tail_optional(0, counter, m);
    return () => {
      const $result = $initialStep();
      if (!$result[0]) {
        return $result[1];
      }
      let $argument0$1 = $result[2];
      let $argument1$1 = $result[3];
      while (true) {
        const $currentArgument0$1 = $argument0$1;
        const $currentArgument1$1 = $argument1$1;
        if ($currentArgument1$1 === "Nothing") {
          return $currentArgument0$1.value;
        }
        if ($currentArgument1$1.tag === "Just") {
          const { _1: n$1 } = $currentArgument1$1;
          let $unit$1;
          const section467$1 = $currentArgument0$1.value;
          const $value$1 = section467$1 + n$1 | 0;
          $currentArgument0$1.value = $value$1;
          $unit$1 = Data_Unit.unit;
          $argument0$1 = $currentArgument0$1;
          $argument1$1 = n$1 <= (1 | 0) ? "Nothing" : {
            tag: "Just",
            _1: n$1 - (1 | 0) | 0
          };
          continue;
        }
        throw $runtime.patternFailure();
      }
    };
  };
}
export function optionalFrom(counter) {
  return (n) => {
    return optional(counter)({
      tag: "Just",
      _1: n
    });
  };
}
export const mark = $foreign["mark"];
export const fresh = /* @__PURE__ */ (() => {
  return () => {
    return { value: 0 | 0 };
  };
})();
export const closures = /* @__PURE__ */ (() => {
  const $value = [];
  return () => {
    return { value: $value };
  };
})();
