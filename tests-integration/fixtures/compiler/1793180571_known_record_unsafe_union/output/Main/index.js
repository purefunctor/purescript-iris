import * as Record_Unsafe_Union from "../Record.Unsafe.Union/index.js";
export function literalUnion(value) {
  return {
    x: value,
    y: 2 | 0,
    z: 30 | 0
  };
}
export function literalUnionFn(value) {
  return {
    x: 1 | 0,
    y: value,
    z: 30 | 0
  };
}
export function unionWithLiteral(right) {
  return Record_Unsafe_Union.unsafeUnionFn({
    x: 1 | 0,
    y: 2 | 0
  }, right);
}
export function overlap(f) {
  return {
    x: f(1 | 0),
    y: 2 | 0,
    z: f(3 | 0)
  };
}
export function overlapFn(f) {
  return {
    x: f(1 | 0),
    y: 2 | 0,
    z: f(3 | 0)
  };
}
