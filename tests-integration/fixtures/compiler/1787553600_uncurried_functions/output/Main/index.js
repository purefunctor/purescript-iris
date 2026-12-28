import * as Data_Function_Uncurried from "../Data.Function.Uncurried/index.js";
import "../Lookalike/index.js";
import * as $foreign from "./foreign.js";
export function made(first, second) {
  return second;
}
export function madeNested(first, second, third) {
  return third;
}
export function madeCaptured(captured) {
  return (first, second) => captured;
}
export function madeWithCurriedResult(first, second) {
  return (third) => third;
}
export function chooseSecondCurried(first) {
  return (second) => {
    return second;
  };
}
export function lookalikeMade(first) {
  return (second) => {
    return second;
  };
}
export const chooseSecond = $foreign["chooseSecond"];
export const directRun = chooseSecond(1 | 0, 42 | 0);
export const directMadeRun = 42 | 0;
export const directNestedRun = 42 | 0;
export const directCapturedRun = 42 | 0;
export const directCurriedResultRun = 42 | 0;
export const partialRun = (/* @__PURE__ */ Data_Function_Uncurried.runFn2(chooseSecond))(1 | 0);
export const indirectMake = Data_Function_Uncurried.mkFn2(chooseSecondCurried);
export const lookalikeRun = 42 | 0;
