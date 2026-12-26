import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as $foreign from "./foreign.js";
import * as $runtime from "../runtime.js";
export function countdown(counter) {
  return (n) => {
    const $tail_countdown = ($state, $argument0, $argument1) => {
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        const $scrutinee = mark("pure " + /* @__PURE__ */ Data_Show.show(Data_Show.showInt)($currentArgument1))($currentArgument1);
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
      let $step;
      $step = $initialStep;
      while (true) {
        const $result = $step();
        if (!$result[0]) {
          return $result[1];
        }
        $step = $tail_countdown($result[1], $result[2], $result[3]);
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
      let $step;
      $step = $initialStep;
      while (true) {
        const $result = $step();
        if (!$result[0]) {
          return $result[1];
        }
        $step = $tail_capture($result[1], $result[2], $result[3]);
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
          let $step;
          $step = $initialStep;
          while (true) {
            const $result = $step();
            if (!$result[0]) {
              return $result[1];
            }
            $step = $tail_swap($result[1], $result[2], $result[3], $result[4], $result[5]);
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
      let $step;
      $step = $initialStep;
      while (true) {
        const $result = $step();
        if (!$result[0]) {
          return $result[1];
        }
        $step = $tail_branches($result[1], $result[2], $result[3]);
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
        throw new Error("Pattern match failure");
      }
    };
    const $initialStep = $tail_optional(0, counter, m);
    return () => {
      let $step;
      $step = $initialStep;
      while (true) {
        const $result = $step();
        if (!$result[0]) {
          return $result[1];
        }
        $step = $tail_optional($result[1], $result[2], $result[3]);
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
