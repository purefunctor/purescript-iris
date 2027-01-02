export function test(monadRecMDict) {
  return (a) => ((x) => monadRecMDict.Monad0().Applicative0().pure(x))(a);
}
export function test2(monadRecMDict) {
  return (ma) => {
    return ((x) => {
      const Monad0Dict = monadRecMDict.Monad0();
      return Monad0Dict.Bind1().bind(x)(Monad0Dict.Applicative0().pure);
    })(ma);
  };
}
export function test3(monadRecMDict) {
  return (mi) => ((x) => monadRecMDict.Monad0().Applicative0().Apply0().Functor0().map((y) => y)(x))(mi);
}
