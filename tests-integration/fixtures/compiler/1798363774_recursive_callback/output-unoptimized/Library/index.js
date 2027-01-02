import * as $foreign from "./foreign.js";
export function fold(step) {
  return (seed) => {
    const go = (acc) => {
      return (n) => {
        let $argument0 = acc;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          if ($currentArgument1 === (0 | 0)) {
            return $currentArgument0;
          } else {
            $argument0 = step($currentArgument0)($currentArgument1);
            $argument1 = $currentArgument1 - (1 | 0) | 0;
            continue;
          }
        }
      };
    };
    return go(seed);
  };
}
export const observe = $foreign["observe"];
