import * as $foreign from "./foreign.js";
export function add(left) {
  return (right) => {
    return left;
  };
}
export function multiply(left) {
  return (right) => {
    return right;
  };
}
export function append(left) {
  return (right) => {
    return left;
  };
}
export function implicitApplications(firstADict) {
  return (secondBDict) => {
    return (left) => (right) => interleaved(firstADict)(left)(secondBDict)(right);
  };
}
export const interleaved = $foreign["interleaved"];
export const precedence = /* @__PURE__ */ add(1 | 0)(/* @__PURE__ */ multiply(2 | 0)(3 | 0));
export const leftAssociative = /* @__PURE__ */ add(/* @__PURE__ */ add(1 | 0)(2 | 0))(3 | 0);
export const rightAssociative = /* @__PURE__ */ append(1 | 0)(/* @__PURE__ */ append(2 | 0)(3 | 0));
