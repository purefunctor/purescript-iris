export function advance(dictionary) {
  return dictionary.advance;
}
function stepInt_advance(start) {
  const go = ($int) => {
    return ($int$1) => {
      let $argument0 = $int;
      let $argument1 = $int$1;
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument1 === (0 | 0)) {
          return $currentArgument0;
        }
        $argument0 = $currentArgument0 + (3 | 0) | 0;
        $argument1 = $currentArgument1 - (1 | 0) | 0;
        continue;
      }
    };
  };
  return go(start);
}
export const stepInt = { advance: stepInt_advance };
export const advanceInt = stepInt_advance;
