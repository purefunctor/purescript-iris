import * as $runtime from "../runtime.js";
import "../Data.Array/index.js";
export function pick(xs) {
  return (b) => {
    const $has = !(0 >= xs.length);
    const $item = $has && xs[0];
    if ($has && b === true) {
      return $item;
    }
    if ($has && b === false) {
      return 1 | 0;
    }
    if (!$has) {
      return 2 | 0;
    }
    throw $runtime.patternFailure();
  };
}
