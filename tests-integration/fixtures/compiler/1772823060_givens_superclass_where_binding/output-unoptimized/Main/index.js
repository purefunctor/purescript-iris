import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
export function test(monadRecMDict) {
  return (a) => {
    const go = (x) => {
      return Control_Applicative.pure(monadRecMDict.Monad0().Applicative0())(x);
    };
    return go(a);
  };
}
export function test2(monadRecMDict) {
  return (ma) => {
    const go = (x) => {
      const Monad0Dict = monadRecMDict.Monad0();
      return Control_Bind.bind(Monad0Dict.Bind1())(x)(Control_Applicative.pure(Monad0Dict.Applicative0()));
    };
    return go(ma);
  };
}
export function test3(monadRecMDict) {
  return (mi) => {
    const go = (x) => {
      return Data_Functor.map(monadRecMDict.Monad0().Applicative0().Apply0().Functor0())((y) => y)(x);
    };
    return go(mi);
  };
}
