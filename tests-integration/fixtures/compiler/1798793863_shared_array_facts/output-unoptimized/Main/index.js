import * as Data_Array from "../Data.Array/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
export function sample(read) {
  const values = [
    read(7 | 0),
    12 | 0,
    read(3 | 0)
  ];
  const array = values;
  const index = values.length - (2 | 0) | 0;
  let $result;
  if (index < (0 | 0) || index >= array.length) {
    $result = 0 | 0;
  } else {
    const n = array[index];
    $result = n + values.length | 0;
  }
  const score = $result;
  return {
    values,
    score
  };
}
export function choose(read) {
  const values = [read(2 | 0), read(4 | 0)];
  if (values.length === (2 | 0)) {
    return values;
  } else {
    return [];
  }
}
export function lookupShared(read) {
  const values = [
    read(8 | 0),
    11 | 0,
    read(19 | 0)
  ];
  return [
    Data_Array.index(values)(-1 | 0),
    Data_Array.index(values)(1 | 0),
    Data_Array.index(values)(2 | 0),
    Data_Array.index(values)(3 | 0)
  ];
}
export function miss(read) {
  const values = [read(4 | 0), read(7 | 0)];
  return Data_Array.index(values)(2 | 0);
}
export function lookupCallback(row) {
  return ((run) => Data_Maybe.maybe(0 | 0)((f) => f(7 | 0))(Data_Array.index([run])(0 | 0)))(row.run);
}
export function sharedCallback(other) {
  return (row) => {
    return ((run) => {
      const callbacks = [other, run];
      return Data_Maybe.maybe(0 | 0)((f) => f(9 | 0))(Data_Array.index(callbacks)(1 | 0));
    })(row.run);
  };
}
export const inner = [
  3 | 0,
  5 | 0,
  7 | 0
];
export const outer = [[1 | 0], inner];
export const selected = Data_Array.index(outer)(1 | 0);
export const size = Data_Functor.map(Data_Maybe.functorMaybe)(Data_Array.length)(Data_Array.index(outer)(1 | 0));
