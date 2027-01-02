import * as $runtime from "../runtime.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Monad_Rec_Class from "../Control.Monad.Rec.Class/index.js";
import * as Control_Monad_State_Class from "../Control.Monad.State.Class/index.js";
import * as Uncurried_State from "../Uncurried.State/index.js";
import * as Uncurried_StateT from "../Uncurried.StateT/index.js";
export function pack(size) {
  return (stock) => {
    const fill = (boxes) => {
      return Control_Bind.bind(Uncurried_StateT.bindStateT)(Control_Monad_State_Class.get(Uncurried_StateT.monadStateStateT))((available) => size <= (0 | 0) || available < size ? applicativeStateTIntIdentityDictPure({
        tag: "Done",
        _1: boxes
      }) : Control_Bind.discard(Control_Bind.discardUnit)(Uncurried_StateT.bindStateT)(Control_Monad_State_Class.put(Uncurried_StateT.monadStateStateT)(available - size | 0))(($unit) => applicativeStateTIntIdentityDictPure({
        tag: "Loop",
        _1: boxes + (1 | 0) | 0
      })));
    };
    const $scrutinee = Uncurried_State.runState(stock)(Control_Monad_Rec_Class.tailRecM(Uncurried_StateT.monadRecStateT)(fill)(0 | 0));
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
