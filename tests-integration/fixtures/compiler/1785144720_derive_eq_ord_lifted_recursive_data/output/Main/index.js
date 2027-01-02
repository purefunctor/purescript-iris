import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
export function eqMu(eq1FDict) {
  return { eq: (left) => {
    return (right) => {
      const left0 = left;
      const right0 = right;
      if (Data_Eq.eq1(eq1FDict)(eqMu(eq1FDict))(left0)(right0)) {
        return true;
      } else {
        return false;
      }
    };
  } };
}
export function ordMu(ord1FDict) {
  return {
    Eq0: () => eqMu(ord1FDict.Eq10()),
    compare: (left) => {
      return (right) => {
        const left0 = left;
        const right0 = right;
        const $scrutinee = Data_Ord.compare1(ord1FDict)(ordMu(ord1FDict))(left0)(right0);
        if ($scrutinee === "EQ") {
          return "EQ";
        }
        const ordering = $scrutinee;
        return ordering;
      };
    }
  };
}
