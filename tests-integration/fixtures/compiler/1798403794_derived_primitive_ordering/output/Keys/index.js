import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
const ordIntDictCompare = /* @__PURE__ */ Data_Ord.compare(Data_Ord.ordInt);
export const eqKey = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      const left0 = left;
      const right0 = right;
      if (left0 === right0) {
        return true;
      } else {
        return false;
      }
    };
  } };
})();
export const ordKey = /* @__PURE__ */ (() => {
  return {
    Eq0: () => eqKey,
    compare: (left) => {
      return (right) => {
        const left0 = left;
        const right0 = right;
        const $scrutinee = /* @__PURE__ */ ordIntDictCompare(left0)(right0);
        if ($scrutinee === "EQ") {
          return "EQ";
        }
        const ordering = $scrutinee;
        return ordering;
      };
    }
  };
})();
export const eqFlag = Data_Eq.eqBoolean;
export const ordFlag = Data_Ord.ordBoolean;
export const eqNestedFlag = eqFlag;
export const ordNestedFlag = ordFlag;
export const eqDescending = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      const left0 = left;
      const right0 = right;
      if (left0 === right0) {
        return true;
      } else {
        return false;
      }
    };
  } };
})();
export const ordDescending = {
  Eq0: () => eqDescending,
  compare: (left) => (right) => /* @__PURE__ */ ordIntDictCompare(right)(left)
};
export const eqReverseKey = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      const left0 = left;
      const right0 = right;
      if (/* @__PURE__ */ Data_Eq.eq(eqDescending)(left0)(right0)) {
        return true;
      } else {
        return false;
      }
    };
  } };
})();
export const ordReverseKey = /* @__PURE__ */ (() => {
  return {
    Eq0: () => eqReverseKey,
    compare: (left) => {
      return (right) => {
        const left0 = left;
        const right0 = right;
        const $scrutinee = /* @__PURE__ */ Data_Ord.compare(ordDescending)(left0)(right0);
        if ($scrutinee === "EQ") {
          return "EQ";
        }
        const ordering = $scrutinee;
        return ordering;
      };
    }
  };
})();
export const eqNestedReverse = eqReverseKey;
export const ordNestedReverse = ordReverseKey;
