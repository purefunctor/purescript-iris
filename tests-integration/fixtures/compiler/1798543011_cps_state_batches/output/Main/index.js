import * as $runtime from "../runtime.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import "../Control.Bind/index.js";
import * as Control_Monad_Rec_Class from "../Control.Monad.Rec.Class/index.js";
import "../Control.Monad.State.Class/index.js";
import * as Uncurried_State from "../Uncurried.State/index.js";
import * as Uncurried_StateT from "../Uncurried.StateT/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function pack(size) {
  return (stock) => {
    const $scrutinee = Uncurried_State.runState(stock)(/* @__PURE__ */ Control_Monad_Rec_Class.tailRecM(Uncurried_StateT.monadRecStateT)((boxes) => {
      return (environment, state0, more, lift_, error, done) => {
        return more(($unit) => {
          return more(($unit$1) => {
            if (size <= (0 | 0) || state0 < size) {
              const a = {
                tag: "Done",
                _1: boxes
              };
              return more(($unit$2) => done(state0, a, Data_Unit.unit));
            } else {
              const s = state0 - size | 0;
              return more(($unit$3) => {
                return more(($unit$4) => {
                  const a$1 = {
                    tag: "Loop",
                    _1: boxes + (1 | 0) | 0
                  };
                  return more(($unit$5) => more(($unit$6) => done(s, a$1, Data_Unit.unit)));
                });
              });
            }
          });
        });
      };
    })(0 | 0));
    if ($scrutinee.tag === "Tuple") {
      return {
        boxes: $scrutinee._1,
        remaining: $scrutinee._2
      };
    }
    throw $runtime.patternFailure();
  };
}
const applicativeStateTIntIdentityDictPure = /* @__PURE__ */ Control_Applicative.pure(Uncurried_StateT.applicativeStateT);
