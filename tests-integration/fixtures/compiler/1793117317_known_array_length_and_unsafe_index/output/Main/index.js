import "../Data.Array/index.js";
import * as Foreign_Object_Unsafe from "../Foreign.Object.Unsafe/index.js";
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
  return (values) => Data_Function_Uncurried.runFn2(Data_Array_unsafeIndexImpl)(values);
}
export function readTwice(values) {
  return (i) => {
    if (i < (0 | 0) || i >= values.length) {
      return "missing";
    } else {
      const x = values[i];
      return x + x;
    }
  };
}
export function callAt(values) {
  return (i) => {
    const $function = values[i];
    return $function(7 | 0);
  };
}
export function callPair(values) {
  return (i) => {
    const $function = values[i];
    return $function(3 | 0, 7 | 0);
  };
}
export function callKey(values) {
  return (key) => {
    return (argument) => {
      const $function = values[key];
      return $function(argument(3 | 0));
    };
  };
}
export function lookupKey(values) {
  return Foreign_Object_Unsafe.unsafeIndex(values);
}
