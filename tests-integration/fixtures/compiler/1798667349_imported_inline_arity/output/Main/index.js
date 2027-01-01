import * as $runtime from "../runtime.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function eager(f) {
  const $b = f(Data_Unit.unit);
  return ($maybe) => {
    if ($maybe === "Nothing") {
      return $b;
    }
    if ($maybe.tag === "Just") {
      return (1 | 0) + $maybe._1 | 0;
    }
    throw $runtime.patternFailure();
  };
}
export function partial(f) {
  return Data_Maybe["maybe'"](f)(semiringIntDictAdd(1 | 0));
}
export function saturated(f) {
  return (m) => {
    if (m === "Nothing") {
      return f(Data_Unit.unit);
    }
    if (m.tag === "Just") {
      return (1 | 0) + m._1 | 0;
    }
    throw $runtime.patternFailure();
  };
}
function semiringIntDictAdd(left) {
  return (right) => {
    return left + right | 0;
  };
}
