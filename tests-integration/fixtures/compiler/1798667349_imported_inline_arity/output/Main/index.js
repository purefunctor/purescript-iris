import * as $runtime from "../runtime.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function eager(f) {
  const $b = f(Data_Unit.unit);
  const $function = /* @__PURE__ */ semiringIntDictAdd(1 | 0);
  return ($maybe) => {
    if ($maybe === "Nothing") {
      return $b;
    }
    if ($maybe.tag === "Just") {
      return $function($maybe._1);
    }
    throw $runtime.patternFailure();
  };
}
export function partial(f) {
  return Data_Maybe["maybe'"](f)(/* @__PURE__ */ semiringIntDictAdd(1 | 0));
}
export function saturated(f) {
  return (m) => {
    const $function = /* @__PURE__ */ semiringIntDictAdd(1 | 0);
    if (m === "Nothing") {
      return f(Data_Unit.unit);
    }
    if (m.tag === "Just") {
      return $function(m._1);
    }
    throw $runtime.patternFailure();
  };
}
const semiringIntDictAdd = /* @__PURE__ */ Data_Semiring.add(Data_Semiring.semiringInt);
