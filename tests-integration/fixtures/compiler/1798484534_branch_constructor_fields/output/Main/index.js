import * as $runtime from "../runtime.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
export const Empty = "Empty";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export const Action = ($value0) => ($value1) => ({
  tag: "Action",
  _1: $value0,
  _2: $value1
});
export const Call = ($value0) => ($value1) => ($value2) => ({
  tag: "Call",
  _1: $value0,
  _2: $value1,
  _3: $value2
});
export function pick(left) {
  return (pair) => {
    if (pair === "Empty") {
      return 0 | 0;
    }
    if (pair.tag === "Pair") {
      const { _1: x, _2: y } = pair;
      if (left) {
        return x;
      } else {
        return y;
      }
    }
    throw $runtime.patternFailure();
  };
}
export function apply(left) {
  return (pair) => {
    if (pair === "Empty") {
      return 0 | 0;
    }
    if (pair.tag === "Pair") {
      const { _1: f, _2: g } = pair;
      if (left) {
        return f(1 | 0);
      } else {
        return g(2 | 0);
      }
    }
    throw $runtime.patternFailure();
  };
}
export function run(count) {
  return (left) => {
    return (pair) => {
      const $tail_run = ($state, $argument0, $argument1, $argument2) => {
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          const $currentArgument2 = $argument2;
          let $result;
          $case: {
            if ($currentArgument2 === "Empty") {
              $result = () => {
                return 0 | 0;
              };
              break $case;
            }
            if ($currentArgument2.tag === "Pair") {
              const { _1: x, _2: y } = $currentArgument2;
              if ($currentArgument1) {
                $result = x;
                break $case;
              } else {
                $result = y;
                break $case;
              }
            }
            throw $runtime.patternFailure();
          }
          return () => {
            const result = $result();
            if ($currentArgument0 <= (0 | 0)) {
              return [false, result];
            } else {
              const $tailArgument = $currentArgument0 - (1 | 0) | 0;
              const $tailArgument$1 = !$currentArgument1;
              return [
                true,
                0,
                $tailArgument,
                $tailArgument$1,
                $currentArgument2
              ];
            }
          };
        }
      };
      const $initialStep = $tail_run(0, count, left, pair);
      return () => {
        const $result$1 = $initialStep();
        if (!$result$1[0]) {
          return $result$1[1];
        }
        let $argument0$1 = $result$1[2];
        let $argument1$1 = $result$1[3];
        let $argument2$1 = $result$1[4];
        while (true) {
          const $currentArgument0$1 = $argument0$1;
          const $currentArgument1$1 = $argument1$1;
          const $currentArgument2$1 = $argument2$1;
          let result$1;
          $case$1: {
            if ($currentArgument2$1 === "Empty") {
              result$1 = 0 | 0;
              break $case$1;
            }
            if ($currentArgument2$1.tag === "Pair") {
              const { _1: x$1, _2: y$1 } = $currentArgument2$1;
              if ($currentArgument1$1) {
                result$1 = x$1();
                break $case$1;
              } else {
                result$1 = y$1();
                break $case$1;
              }
            }
            throw $runtime.patternFailure();
          }
          if ($currentArgument0$1 <= (0 | 0)) {
            return result$1;
          } else {
            $argument0$1 = $currentArgument0$1 - (1 | 0) | 0;
            $argument1$1 = !$currentArgument1$1;
            $argument2$1 = $currentArgument2$1;
            continue;
          }
        }
      };
    };
  };
}
export function share(left) {
  return (pair) => {
    if (pair === "Empty") {
      return /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
    }
    if (pair.tag === "Pair") {
      const { _1: x, _2: y } = pair;
      if (left) {
        return (n) => n + x | 0;
      } else {
        return (n$1) => (n$1 + y | 0) + y | 0;
      }
    }
    throw $runtime.patternFailure();
  };
}
export function runAction($action) {
  if ($action.tag === "Action") {
    const { _1: action, _2: offset } = $action;
    return action() + offset | 0;
  } else {
    throw $runtime.patternFailure();
  }
}
export function invoke($call) {
  if ($call.tag === "Call") {
    const { _1: f, _2: x, _3: y } = $call;
    return f(x)(y);
  } else {
    throw $runtime.patternFailure();
  }
}
