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
    return (left) => (right) => /* @__PURE__ */ interleaved(firstADict)(left)(secondBDict)(right);
  };
}
export const interleaved = $foreign["interleaved"];
export const precedence = /* @__PURE__ */ (() => {
  const right = 3 | 0;
  return 1 | 0;
})();
export const leftAssociative = ((right) => 1 | 0)(2 | 0);
export const rightAssociative = /* @__PURE__ */ (() => {
  const right = 2 | 0;
  return 1 | 0;
})();
