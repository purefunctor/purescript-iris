import * as Data_Array from "../Data.Array/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
export function sample(read) {
  return {
    values: [
      read(7 | 0),
      12 | 0,
      read(3 | 0)
    ],
    score: 15 | 0
  };
}
export function choose(read) {
  return [read(2 | 0), read(4 | 0)];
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
export const inner = [
  3 | 0,
  5 | 0,
  7 | 0
];
export const outer = [[1 | 0], inner];
export const selected = Data_Array.index(outer)(1 | 0);
export const size = Data_Functor.map(Data_Maybe.functorMaybe)(Data_Array.length)(Data_Array.index(outer)(1 | 0));
