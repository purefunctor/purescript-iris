export function advance(dictionary) {
  return dictionary.advance;
}
export const stepInt = /* @__PURE__ */ (() => {
  return { advance: (start) => {
    const go = ($int) => {
      return ($int$1) => {
        let $argument0 = $int;
        let $argument1 = $int$1;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          if ($currentArgument1 === (0 | 0)) {
            const value = $currentArgument0;
            return value;
          }
          const value$1 = $currentArgument0;
          const n = $currentArgument1;
          $argument0 = value$1 + (3 | 0) | 0;
          $argument1 = n - (1 | 0) | 0;
          continue;
        }
      };
    };
    return go(start);
  } };
})();
export const advanceInt = /* @__PURE__ */ advance(stepInt);
