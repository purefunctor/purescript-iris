import * as $runtime from "../runtime.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Monad_Writer_Class from "../Control.Monad.Writer.Class/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Uncurried_Writer from "../Uncurried.Writer/index.js";
import * as Uncurried_WriterT from "../Uncurried.WriterT/index.js";
export function receipt(first) {
  return (second) => {
    const print = discardUnitDictDiscard(bindWriterTStringIdentityDict)(monadTellStringWriterTStringIdentityDictTell("Items:\n"))(($unit) => {
      return Control_Bind.bind(bindWriterTStringIdentityDict)(Control_Monad_Writer_Class.listen(Uncurried_WriterT.monadWriterWriterT(Data_Monoid.monoidString))(discardUnitDictDiscard(bindWriterTStringIdentityDict)(monadTellStringWriterTStringIdentityDictTell(first + "\n"))(($unit$1) => monadTellStringWriterTStringIdentityDictTell(second + "\n"))))(($tuple) => {
        if ($tuple.tag === "Tuple") {
          const { _2: items } = $tuple;
          return discardUnitDictDiscard(bindWriterTStringIdentityDict)(monadTellStringWriterTStringIdentityDictTell("Paid\n"))(($unit$2) => Control_Applicative.pure(Uncurried_WriterT.applicativeWriterT(Data_Monoid.monoidString))(items));
        } else {
          throw $runtime.patternFailure();
        }
      });
    });
    const $scrutinee = Uncurried_Writer.runWriter(Data_Monoid.monoidString)(print);
    if ($scrutinee.tag === "Tuple") {
      return {
        items: $scrutinee._1,
        text: $scrutinee._2
      };
    }
    throw $runtime.patternFailure();
  };
}
const bindWriterTStringIdentityDict = /* @__PURE__ */ Uncurried_WriterT.bindWriterT(Data_Monoid.monoidString);
const discardUnitDictDiscard = /* @__PURE__ */ Control_Bind.discard(Control_Bind.discardUnit);
const monadTellStringWriterTStringIdentityDict = /* @__PURE__ */ Uncurried_WriterT.monadTellWriterT(Data_Monoid.monoidString);
const monadTellStringWriterTStringIdentityDictTell = /* @__PURE__ */ Control_Monad_Writer_Class.tell(monadTellStringWriterTStringIdentityDict);
