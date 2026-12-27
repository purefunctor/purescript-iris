import "../Data.Array/index.js";
import * as Data_Function_Uncurried from "../Data.Function.Uncurried/index.js";
import { unsafeIndexImpl as Data_Array_unsafeIndexImpl } from "../Data.Array/foreign.js";
export function arrayLength(values) {
  return values.length;
}
export function firstValue(values) {
  return values[0 | 0];
}
export function lastValue(values) {
  return values[values.length - (1 | 0) | 0];
}
export function indexWith(partialDict) {
  return (values) => /* @__PURE__ */ Data_Function_Uncurried.runFn2(Data_Array_unsafeIndexImpl)(values);
}
export function readTwice(values) {
  return (i) => {
    if (i >= (0 | 0) && i < values.length) {
      const x = values[i];
      return x + x;
    } else {
      return "missing";
    }
  };
}
export function firstOrEmpty(values) {
  if ((0 | 0) < values.length) {
    return values[0 | 0];
  } else {
    return "";
  }
}
