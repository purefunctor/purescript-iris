import "../Control.Apply/index.js";
import "../Data.Eq/index.js";
import "../Data.Function/index.js";
import "../Data.HeytingAlgebra/index.js";
import "../Data.Maybe/index.js";
import "../Data.Ring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function distance(project) {
  return (x) => (y) => project(x) - project(y) | 0;
}
export function select(f) {
  return (g) => {
    return (x) => f(x)(g(x));
  };
}
export function staged(f) {
  return (b) => {
    return !f(Data_Unit.unit) || b;
  };
}
export function changed(enabled) {
  return (previous) => {
    return (current) => {
      let $result;
      if (enabled) {
        let $result$1;
        $case: {
          if (previous === "Nothing" && current === "Nothing") {
            $result$1 = true;
            break $case;
          }
          if (previous.tag === "Just" && current.tag === "Just") {
            const { _1: left0 } = previous;
            const { _1: right0 } = current;
            const tail = left0.start === right0.start;
            $result$1 = left0.end === right0.end && tail;
            break $case;
          }
          $result$1 = false;
          break $case;
        }
        $result = $result$1 === false;
      } else {
        $result = false;
      }
      return $result;
    };
  };
}
