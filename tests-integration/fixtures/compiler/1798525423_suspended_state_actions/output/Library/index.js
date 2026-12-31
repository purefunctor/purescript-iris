import * as $runtime from "../runtime.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
export function suspend(dictionary) {
  return dictionary.suspend;
}
export function suspendAction(monoidWDict) {
  return { suspend: (step) => {
    return ($unit, s, more, done) => {
      return more(($unit$1) => {
        const $scrutinee = step(s);
        if ($scrutinee.tag === "Tuple") {
          return done($scrutinee._2, $scrutinee._1, /* @__PURE__ */ Data_Semigroup.append(/* @__PURE__ */ monoidWDict.Semigroup0())(/* @__PURE__ */ Data_Monoid.mempty(monoidWDict))(/* @__PURE__ */ Data_Monoid.mempty(monoidWDict)));
        }
        throw $runtime.patternFailure();
      });
    };
  } };
}
export const suspendState = /* @__PURE__ */ suspendAction(Data_Monoid.monoidUnit);
