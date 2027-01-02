import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Monad from "../Control.Monad/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function force(f) {
  return f(Data_Unit.unit);
}
export function combined(x) {
  return (y) => {
    return Control_Apply.apply(applyLazy)(Data_Functor.map(functorLazy)(Data_Semiring.add(Data_Semiring.semiringInt))(x))(y);
  };
}
export const monadLazy = {
  Applicative0: () => applicativeLazy,
  Bind1: () => bindLazy
};
export const functorLazy = { map: /* @__PURE__ */ Control_Monad.liftM1(monadLazy) };
export const applyLazy = {
  Functor0: () => functorLazy,
  apply: /* @__PURE__ */ Control_Monad.ap(monadLazy)
};
export const applicativeLazy = {
  Apply0: () => applyLazy,
  pure: (a) => ($unit) => a
};
export const bindLazy = {
  Apply0: () => applyLazy,
  bind: (a) => (k) => k(a(Data_Unit.unit))
};
export const incremented = /* @__PURE__ */ Data_Functor.map(functorLazy)((section110) => section110 + (1 | 0) | 0);
