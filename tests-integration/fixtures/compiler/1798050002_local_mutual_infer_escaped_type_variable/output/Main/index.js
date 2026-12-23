import * as Data_Unit from "../Data.Unit/index.js";
export const main = /* @__PURE__ */ (() => {
  const $tail_second_first = ($state, $argument0) => {
    while (true) {
      switch ($state) {
        // second
        case 0: {
          const $currentArgument0 = $argument0;
          if ($currentArgument0 === "Nothing") {
            const $value = [];
            return () => {
              const cell = { value: $value };
              const $tailArgument = {
                tag: "Just",
                _1: cell
              };
              return [
                true,
                1,
                $tailArgument
              ];
            };
          }
          if ($currentArgument0.tag === "Just") {
            const { _1: r } = $currentArgument0;
            const $value$1 = [1 | 0];
            return () => {
              r.value = $value$1;
              return [false, Data_Unit.unit];
            };
          }
          throw new Error("Pattern match failure");
        }
        // first
        case 1: {
          const $currentArgument0$1 = $argument0;
          $argument0 = $currentArgument0$1;
          $state = 0;
          continue;
        }
      }
    }
  };
  const second = ($maybe) => {
    const $initialStep = $tail_second_first(0, $maybe);
    return () => {
      let $step;
      $step = $initialStep;
      while (true) {
        const $result = $step();
        if (!$result[0]) {
          return $result[1];
        }
        $step = $tail_second_first($result[1], $result[2]);
      }
    };
  };
  const first = (m) => {
    const $initialStep$1 = $tail_second_first(1, m);
    return () => {
      let $step$1;
      $step$1 = $initialStep$1;
      while (true) {
        const $result$1 = $step$1();
        if (!$result$1[0]) {
          return $result$1[1];
        }
        $step$1 = $tail_second_first($result$1[1], $result$1[2]);
      }
    };
  };
  return first("Nothing");
})();
