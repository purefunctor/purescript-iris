import "../Data.Unit/index.js";
export function readBeforeWrite(value) {
  return () => {
    let reference = value;
    const before = reference;
    const $value = value + (4 | 0) | 0;
    reference = $value;
    const after = reference;
    return /* @__PURE__ */ Math.imul(before, 10 | 0) + after | 0;
  };
}
export function sumTwo(left) {
  return (right) => {
    return () => {
      let first = left;
      let second = right;
      const section120 = first;
      const $value = section120 + (1 | 0) | 0;
      first = $value;
      const a = first;
      const b = second;
      return a + b | 0;
    };
  };
}
export function escapes(value) {
  return () => {
    const reference = { value };
    const $value = /* @__PURE__ */ Math.imul(value, 2 | 0);
    reference.value = $value;
    return reference;
  };
}
export function passedToFunction(value) {
  return () => {
    let reference = value;
    const section218 = reference;
    const $value = section218 + (1 | 0) | 0;
    reference = $value;
    return reference;
  };
}
