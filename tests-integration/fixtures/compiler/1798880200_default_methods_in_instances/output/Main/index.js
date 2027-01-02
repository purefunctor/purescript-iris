import * as Control_Monad from "../Control.Monad/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function force(f) {
  return f(Data_Unit.unit);
}
export function incremented(a) {
  const a$1 = a(Data_Unit.unit) + (1 | 0) | 0;
  return ($unit) => a$1;
}
export function combined(x) {
  return (y) => {
    const a = x(Data_Unit.unit) + y(Data_Unit.unit) | 0;
    return ($unit) => a;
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
