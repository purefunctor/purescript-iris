import * as $runtime from "../runtime.js";
import "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Monad_Writer_Class from "../Control.Monad.Writer.Class/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Uncurried_Writer from "../Uncurried.Writer/index.js";
import * as Uncurried_WriterT from "../Uncurried.WriterT/index.js";
export function receipt(first) {
  return (second) => {
    const print = (environment, state0, more, lift_, error, done) => {
      return more(($unit) => {
        return more(($unit$1) => {
          const w = first + "\n";
          return more(($unit$2) => {
            return more(($unit$3) => {
              return more(($unit$4) => {
                return more(($unit$5) => {
                  const w$1 = second + "\n";
                  return more(($unit$6) => {
                    const w$2 = w + w$1;
                    return more(($unit$7) => {
                      return more(($unit$8) => {
                        return more(($unit$9) => {
                          return more(($unit$10) => {
                            return more(($unit$11) => {
                              return more(($unit$12) => {
                                const w1 = w$2 + "Paid\n";
                                return more(($unit$13) => done(state0, w$2, "Items:\n" + w1));
                              });
                            });
                          });
                        });
                      });
                    });
                  });
                });
              });
            });
          });
        });
      });
    };
    const $scrutinee = /* @__PURE__ */ Uncurried_Writer.runWriter(Data_Monoid.monoidString)(print);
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
