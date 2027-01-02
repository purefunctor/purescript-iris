import * as Data_Int_Bits from "../Data.Int.Bits/index.js";
export function bitAnd(left) {
  return (right) => {
    return left & right;
  };
}
export function bitOr(left) {
  return (right) => {
    return left | right;
  };
}
export function bitXor(left) {
  return (right) => {
    return left ^ right;
  };
}
export function shiftLeft(value) {
  return (count) => {
    return value << count;
  };
}
export function shiftRight(value) {
  return (count) => {
    return value >> count;
  };
}
export function zeroFillShiftRight(value) {
  return (count) => {
    return value >>> count | 0;
  };
}
export function bitComplement(value) {
  return ~value;
}
export function lowByte(value) {
  return value & (255 | 0) | ~(0 | 0) & (0 | 0);
}
export function successiveShifts(value) {
  return value << (2 | 0) << (3 | 0);
}
export const partiallyAppliedAnd = /* @__PURE__ */ Data_Int_Bits.and(15 | 0);
export const bitLiterals = [
  (11 | 0) & (6 | 0),
  11 | 0 | (6 | 0),
  (11 | 0) ^ (6 | 0)
];
export const shiftLiterals = [
  (1 | 0) << ~(0 | 0),
  ~(6 | 0) >> (33 | 0),
  ~(0 | 0) >>> (32 | 0) | 0,
  ~(0 | 0) >>> (1 | 0) | 0
];
