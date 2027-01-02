import * as Data_Array from "../Data.Array/index.js";
import * as Foreign_Object_Unsafe from "../Foreign.Object.Unsafe/index.js";
export function arrayLength(values) {
  return values.length;
}
export function firstValue(values) {
  return ((partialDict) => values[0 | 0])({});
}
export function lastValue(values) {
  return ((partialDict) => values[values.length - (1 | 0) | 0])({});
}
export function indexWith(partialDict) {
  return (values) => Data_Array.unsafeIndex(partialDict)(values);
}
export function readTwice(values) {
  return (i) => {
    const array = values;
    const index = i;
    if (index < (0 | 0) || index >= array.length) {
      return "missing";
    } else {
      const x = array[index];
      return x + x;
    }
  };
}
export function callAt(values) {
  return (i) => {
    return ((partialDict) => values[i])({})(7 | 0);
  };
}
export function callPair(values) {
  return (i) => {
    return ((partialDict) => values[i])({})(3 | 0, 7 | 0);
  };
}
export function callKey(values) {
  return (key) => {
    return (argument) => {
      return values[key](argument(3 | 0));
    };
  };
}
export function lookupKey(values) {
  return Foreign_Object_Unsafe.unsafeIndex(values);
}
