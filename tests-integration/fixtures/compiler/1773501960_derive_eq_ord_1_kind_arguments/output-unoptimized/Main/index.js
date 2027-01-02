import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
export function eqAppType(eq1FDict) {
  return (eqADict) => {
    return { eq: (left) => {
      return (right) => {
        const left0 = left;
        const right0 = right;
        if (Data_Eq.eq1(eq1FDict)(eqADict)(left0)(right0)) {
          return true;
        } else {
          return false;
        }
      };
    } };
  };
}
export function eq1AppType(eq1FDict) {
  return { eq1: (eqADict) => Data_Eq.eq(eqAppType(eq1FDict)(eqADict)) };
}
export function ordAppType(ord1FDict) {
  return (ordADict) => {
    return {
      Eq0: () => eqAppType(ord1FDict.Eq10())(ordADict.Eq0()),
      compare: (left) => {
        return (right) => {
          const left0 = left;
          const right0 = right;
          const $scrutinee = Data_Ord.compare1(ord1FDict)(ordADict)(left0)(right0);
          if ($scrutinee === "EQ") {
            return "EQ";
          }
          const ordering = $scrutinee;
          return ordering;
        };
      }
    };
  };
}
export function ord1AppType(ord1FDict) {
  return {
    Eq10: () => eq1AppType(ord1FDict.Eq10()),
    compare1: (ordADict) => Data_Ord.compare(ordAppType(ord1FDict)(ordADict))
  };
}
export const newtypeApp = { Coercible0: () => ({}) };
