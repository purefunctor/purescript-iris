import * as $runtime from "../runtime.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
export function suspend(dictionary) {
  return dictionary.suspend;
}
export function suspendAction(monoidWDict) {
  return { suspend: (step) => {
    return ($unit, s, more, done) => {
      return more(($unit$1) => {
        const $scrutinee = step(s);
        if ($scrutinee.tag === "Tuple") {
          return done($scrutinee._2, $scrutinee._1, monoidWDict.Semigroup0().append(monoidWDict.mempty)(monoidWDict.mempty));
        }
        throw $runtime.patternFailure();
      });
    };
  } };
}
export const suspendState = /* @__PURE__ */ suspendAction(Data_Monoid.monoidUnit);
