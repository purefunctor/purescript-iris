import * as Record_Unsafe from "../Record.Unsafe/index.js";
export function readX(point) {
  return point.x;
}
export function readSpacedLabel(person) {
  return person["first name"];
}
export function setX(value) {
  return (point) => {
    return {
      ...point,
      x: value
    };
  };
}
export function addZ(value) {
  return (point) => {
    return {
      ...point,
      z: value
    };
  };
}
export function readLabel(label) {
  return (point) => {
    return Record_Unsafe.unsafeGet(label)(point);
  };
}
export function replace(f) {
  const x = f(1 | 0);
  const x$1 = f(2 | 0);
  return {
    x,
    y: f(3 | 0)
  };
}
export function replaceBoth(f) {
  const x = f(1 | 0);
  const y = f(2 | 0);
  const x$1 = f(3 | 0);
  const y$1 = f(4 | 0);
  const $result$2 = {
    x: x$1,
    y
  };
  const $result$1 = $result$2;
  const $result = $result$1;
  return {
    ...$result,
    x
  };
}
