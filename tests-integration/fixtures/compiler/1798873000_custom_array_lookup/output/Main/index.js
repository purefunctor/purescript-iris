import * as $runtime from "../runtime.js";
import * as Data_Array from "../Data.Array/index.js";
export function pick(xs) {
  return (b) => {
    const $scrutinee = Data_Array.head(xs);
    if ($scrutinee.tag === "Just" && b === true) {
      return $scrutinee._1;
    }
    if ($scrutinee.tag === "Just" && b === false) {
      return 1 | 0;
    }
    if ($scrutinee === "Nothing") {
      return 2 | 0;
    }
    throw $runtime.patternFailure();
  };
}
