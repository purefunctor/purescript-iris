import "../Data.Boolean/index.js";
import "../Data.Semiring/index.js";
export function step(dictionary) {
  return dictionary.step;
}
export function combine(dictionary) {
  return dictionary.combine;
}
export function finish(dictionary) {
  return dictionary.finish;
}
export function repeatStep(stepADict) {
  return (count) => {
    return (start) => {
      const go = (n) => {
        return (value) => {
          let $argument0 = n;
          let $argument1 = value;
          while (true) {
            const $currentArgument0 = $argument0;
            const $currentArgument1 = $argument1;
            if ($currentArgument0 <= (0 | 0)) {
              return $currentArgument1;
            } else {
              $argument0 = $currentArgument0 - (1 | 0) | 0;
              const step$1 = stepADict.step;
              $argument1 = /* @__PURE__ */ step$1($currentArgument1);
              continue;
            }
          }
        };
      };
      return go(count)(start);
    };
  };
}
export function reduce(stepADict) {
  return (n) => {
    return (value) => {
      const $tail_reduce = ($state, $argument0, $argument1, $argument2) => {
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          const $currentArgument2 = $argument2;
          if ($currentArgument1 <= (0 | 0)) {
            const $effect = $currentArgument0.finish;
            return () => {
              return [false, $effect()];
            };
          } else {
            const $action = $currentArgument0.finish;
            return () => {
              const next = $action();
              const $tailArgument = $currentArgument1 - (1 | 0) | 0;
              const combine$1 = $currentArgument0.combine;
              const $tailArgument$1 = combine$1($currentArgument2, next);
              return [
                true,
                0,
                $currentArgument0,
                $tailArgument,
                $tailArgument$1
              ];
            };
          }
        }
      };
      const $initialStep = $tail_reduce(0, stepADict, n, value);
      return () => {
        const $result = $initialStep();
        if (!$result[0]) {
          return $result[1];
        }
        let $argument0$1 = $result[2];
        let $argument1$1 = $result[3];
        let $argument2$1 = $result[4];
        while (true) {
          const $currentArgument0$1 = $argument0$1;
          const $currentArgument1$1 = $argument1$1;
          const $currentArgument2$1 = $argument2$1;
          if ($currentArgument1$1 <= (0 | 0)) {
            const finish$1 = $currentArgument0$1.finish;
            return finish$1();
          } else {
            const $action$1 = $currentArgument0$1.finish;
            const next$1 = $action$1();
            $argument0$1 = $currentArgument0$1;
            $argument1$1 = $currentArgument1$1 - (1 | 0) | 0;
            const combine$2 = $currentArgument0$1.combine;
            $argument2$1 = combine$2($currentArgument2$1, next$1);
            continue;
          }
        }
      };
    };
  };
}
export function sumCopies(semiringADict) {
  return (count) => {
    return (amount) => {
      return (start) => {
        const go = (n) => {
          return (value) => {
            let $argument0 = n;
            let $argument1 = value;
            while (true) {
              const $currentArgument0 = $argument0;
              const $currentArgument1 = $argument1;
              if ($currentArgument0 <= (0 | 0)) {
                return $currentArgument1;
              } else {
                $argument0 = $currentArgument0 - (1 | 0) | 0;
                const add = semiringADict.add;
                $argument1 = /* @__PURE__ */ add($currentArgument1)(amount);
                continue;
              }
            }
          };
        };
        return go(count)(start);
      };
    };
  };
}
export function sumInts(count) {
  return (amount) => {
    return (start) => {
      const go = (n) => {
        return (value) => {
          let $argument0 = n;
          let $argument1 = value;
          while (true) {
            const $currentArgument0 = $argument0;
            const $currentArgument1 = $argument1;
            if ($currentArgument0 <= (0 | 0)) {
              return $currentArgument1;
            } else {
              $argument0 = $currentArgument0 - (1 | 0) | 0;
              $argument1 = $currentArgument1 + amount | 0;
              continue;
            }
          }
        };
      };
      return go(count)(start);
    };
  };
}
