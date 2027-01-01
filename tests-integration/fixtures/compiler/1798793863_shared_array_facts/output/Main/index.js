import * as Data_Array from "../Data.Array/index.js";
import "../Data.Functor/index.js";
import "../Data.Maybe/index.js";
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
  return [
    "Nothing",
    {
      tag: "Just",
      _1: 11 | 0
    },
    Data_Array.index([
      read(8 | 0),
      11 | 0,
      read(19 | 0)
    ])(2 | 0),
    "Nothing"
  ];
}
export function miss(read) {
  const values = [read(4 | 0), read(7 | 0)];
  return "Nothing";
}
export function lookupCallback(row) {
  const run = row.run;
  return run(7 | 0);
}
export function sharedCallback(other) {
  return (row) => {
    const run = row.run;
    return run(9 | 0);
  };
}
export const inner = [
  3 | 0,
  5 | 0,
  7 | 0
];
export const outer = [[1 | 0], inner];
export const selected = {
  tag: "Just",
  _1: inner
};
export const size = {
  tag: "Just",
  _1: 3 | 0
};
