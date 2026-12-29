import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
const ordIntDictCompare = /* @__PURE__ */ Data_Ord.compare(Data_Ord.ordInt);
export const eqKey = { eq: (left) => (right) => left === right };
export const ordKey = {
  Eq0: () => eqKey,
  compare: (left) => (right) => /* @__PURE__ */ ordIntDictCompare(left)(right)
};
export const eqFlag = Data_Eq.eqBoolean;
export const ordFlag = Data_Ord.ordBoolean;
export const eqNestedFlag = eqFlag;
export const ordNestedFlag = ordFlag;
export const eqDescending = { eq: (left) => (right) => left === right };
export const ordDescending = {
  Eq0: () => eqDescending,
  compare: (left) => (right) => /* @__PURE__ */ ordIntDictCompare(right)(left)
};
export const eqReverseKey = { eq: (left) => (right) => left === right };
export const ordReverseKey = {
  Eq0: () => eqReverseKey,
  compare: (left) => (right) => /* @__PURE__ */ ordIntDictCompare(right)(left)
};
export const eqNestedReverse = eqReverseKey;
export const ordNestedReverse = ordReverseKey;
