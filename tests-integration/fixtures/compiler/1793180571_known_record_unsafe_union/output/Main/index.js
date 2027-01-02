import * as Record_Unsafe_Union from "../Record.Unsafe.Union/index.js";
export function literalUnion(value) {
  return {
    y: 2 | 0,
    z: 30 | 0,
    x: value
  };
}
export function literalUnionFn(value) {
  return {
    y: value,
    z: 30 | 0,
    x: 1 | 0
  };
}
export function unionWithLiteral(right) {
  return Record_Unsafe_Union.unsafeUnionFn({
    x: 1 | 0,
    y: 2 | 0
  }, right);
}
export function overlap(f) {
  const x = f(1 | 0);
  const x$1 = f(2 | 0);
  return {
    x,
    z: f(3 | 0),
    y: 2 | 0
  };
}
export function overlapFn(f) {
  return Record_Unsafe_Union.unsafeUnionFn({
    x: f(1 | 0),
    y: 2 | 0
  }, {
    x: f(2 | 0),
    z: f(3 | 0)
  });
}
