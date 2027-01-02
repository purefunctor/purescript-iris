import * as Record_Unsafe from "../Record.Unsafe/index.js";
export function readX(point) {
  return point.x;
}
export function readSpacedLabel(person) {
  return person["first name"];
}
export function setX(value) {
  return (point) => {
    return Record_Unsafe.unsafeSet("x")(value)(point);
  };
}
export function addZ(value) {
  return (point) => {
    return Record_Unsafe.unsafeSet("z")(value)(point);
  };
}
export function readLabel(label) {
  return (point) => {
    return Record_Unsafe.unsafeGet(label)(point);
  };
}
export function replace(f) {
  return Record_Unsafe.unsafeSet("x")(f(1 | 0))({
    x: f(2 | 0),
    y: f(3 | 0)
  });
}
export function replaceBoth(f) {
  return Record_Unsafe.unsafeSet("x")(f(1 | 0))(Record_Unsafe.unsafeSet("y")(f(2 | 0))({
    x: f(3 | 0),
    y: f(4 | 0)
  }));
}
