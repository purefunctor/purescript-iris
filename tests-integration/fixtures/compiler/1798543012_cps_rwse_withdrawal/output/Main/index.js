import * as $runtime from "../runtime.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Control_Monad_Error_Class from "../Control.Monad.Error.Class/index.js";
import * as Control_Monad_Reader_Class from "../Control.Monad.Reader.Class/index.js";
import "../Control.Monad.State.Class/index.js";
import * as Control_Monad_Writer_Class from "../Control.Monad.Writer.Class/index.js";
import * as Data_Either from "../Data.Either/index.js";
import * as Data_Function from "../Data.Function/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Uncurried_RWSE from "../Uncurried.RWSE/index.js";
import * as Uncurried_RWSET from "../Uncurried.RWSET/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function withdraw(amount) {
  return /* @__PURE__ */ bindRWSETIntStringIntDictBind(/* @__PURE__ */ Control_Monad_Reader_Class.ask(/* @__PURE__ */ Uncurried_RWSET.monadAskRWSET(Data_Monoid.monoidString)))((minimum) => {
    return /* @__PURE__ */ bindRWSETIntStringIntDictBind(($r, state0, $function, $function$1, $fn3, done) => done(state0, state0, ""))((balance) => {
      const remaining = balance - amount | 0;
      const kx = remaining < minimum ? /* @__PURE__ */ Control_Monad_Error_Class.throwError(/* @__PURE__ */ Uncurried_RWSET.monadThrowRWSET(Data_Monoid.monoidString))("below reserve") : /* @__PURE__ */ monadTellStringRWSETIntStringDictTell("approved;");
      return (environment, state0$1, more, lift_, error, done$1) => more(($unit) => kx(environment, state0$1, more, lift_, error, (state1, x, w0) => more(($unit$1) => more(($unit$2) => more(($unit$3) => more(($unit$4) => more(($unit$5) => done$1(remaining, Data_Unit.unit, w0 + "debited"))))))));
    });
  });
}
export function run(minimum) {
  return (initial) => {
    return (amount) => {
      const $scrutinee = /* @__PURE__ */ Uncurried_RWSE.runRWSE(Data_Monoid.monoidString)(minimum)(initial)(withdraw(amount));
      if ($scrutinee.tag === "Tuple" && $scrutinee._2.tag === "Tuple") {
        const { _1: result, _2: log } = $scrutinee._2;
        return {
          balance: $scrutinee._1,
          status: Data_Either.either(/* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn))(Data_Function.const("ok"))(result),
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
