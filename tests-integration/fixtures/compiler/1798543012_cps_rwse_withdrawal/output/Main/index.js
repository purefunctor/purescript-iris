import * as $runtime from "../runtime.js";
import * as Control_Bind from "../Control.Bind/index.js";
import "../Control.Category/index.js";
import * as Control_Monad_Error_Class from "../Control.Monad.Error.Class/index.js";
import * as Control_Monad_Reader_Class from "../Control.Monad.Reader.Class/index.js";
import * as Control_Monad_State_Class from "../Control.Monad.State.Class/index.js";
import * as Control_Monad_Writer_Class from "../Control.Monad.Writer.Class/index.js";
import "../Data.Either/index.js";
import "../Data.Function/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Uncurried_RWSE from "../Uncurried.RWSE/index.js";
import * as Uncurried_RWSET from "../Uncurried.RWSET/index.js";
export function withdraw(amount) {
  return bindRWSETIntStringIntDictBind(Control_Monad_Reader_Class.ask(Uncurried_RWSET.monadAskRWSET(Data_Monoid.monoidString)))((minimum) => {
    return bindRWSETIntStringIntDictBind(Control_Monad_State_Class.get(monadStateIntRWSETIntStringDict))((balance) => {
      const remaining = balance - amount | 0;
      return discardUnitDictDiscard(bindRWSETIntStringIntDict)(remaining < minimum ? Control_Monad_Error_Class.throwError(Uncurried_RWSET.monadThrowRWSET(Data_Monoid.monoidString))("below reserve") : monadTellStringRWSETIntStringDictTell("approved;"))(($unit) => discardUnitDictDiscard(bindRWSETIntStringIntDict)(Control_Monad_State_Class.put(monadStateIntRWSETIntStringDict)(remaining))(($unit$1) => monadTellStringRWSETIntStringDictTell("debited")));
    });
  });
}
export function run(minimum) {
  return (initial) => {
    return (amount) => {
      const $scrutinee = Uncurried_RWSE.runRWSE(Data_Monoid.monoidString)(minimum)(initial)(withdraw(amount));
      if ($scrutinee.tag === "Tuple" && $scrutinee._2.tag === "Tuple") {
        const { _1: result, _2: log } = $scrutinee._2;
        const $field = $scrutinee._1;
        let $result;
        $case: {
          if (result.tag === "Left") {
            $result = result._1;
            break $case;
          }
          if (result.tag === "Right") {
            const { _1: b } = result;
            $result = "ok";
            break $case;
          }
          throw $runtime.patternFailure();
        }
        return {
          balance: $field,
          status: $result,
          log
        };
      }
      throw $runtime.patternFailure();
    };
  };
}
const bindRWSETIntStringIntDict = /* @__PURE__ */ Uncurried_RWSET.bindRWSET(Data_Monoid.monoidString);
const monadStateIntRWSETIntStringDict = /* @__PURE__ */ Uncurried_RWSET.monadStateRWSET(Data_Monoid.monoidString);
const discardUnitDictDiscard = /* @__PURE__ */ Control_Bind.discard(Control_Bind.discardUnit);
const monadTellStringRWSETIntStringDict = /* @__PURE__ */ Uncurried_RWSET.monadTellRWSET(Data_Monoid.monoidString);
const bindRWSETIntStringIntDictBind = /* @__PURE__ */ Control_Bind.bind(bindRWSETIntStringIntDict);
const monadTellStringRWSETIntStringDictTell = /* @__PURE__ */ Control_Monad_Writer_Class.tell(monadTellStringRWSETIntStringDict);
