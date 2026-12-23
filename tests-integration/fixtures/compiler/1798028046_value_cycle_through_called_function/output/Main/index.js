import * as Data_Function from "../Data.Function/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
export function inferredBeta(x) {
  return inferredAlpha(x);
}
export function laterInferredBeta(x) {
  return laterInferredAlpha(x);
}
export function checkedBeta(x) {
  return checkedAlpha([x + (1 | 0) | 0]);
}
export function laterCheckedBeta(x) {
  return laterCheckedAlpha([x + (1 | 0) | 0]);
}
const functorArrayDictMap = /* @__PURE__ */ Data_Functor.map(Data_Functor.functorArray);
const showIntDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
export const inferredAlpha = Data_Function.const((x) => x + (1 | 0) | 0)(inferredBeta(1 | 0));
export const laterInferredAlpha = Data_Function.const((x) => x + (1 | 0) | 0)(laterInferredBeta(1 | 0));
export const checkedAlpha = Data_Function.const(/* @__PURE__ */ functorArrayDictMap(showIntDictShow))(checkedBeta(1 | 0));
export const laterCheckedAlpha = Data_Function.const(/* @__PURE__ */ functorArrayDictMap(showIntDictShow))(laterCheckedBeta(1 | 0));
