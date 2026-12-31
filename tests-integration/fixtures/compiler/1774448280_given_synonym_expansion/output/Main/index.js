import * as $foreign from "./foreign.js";
export function coerceRecord(typeEqualsABDict) {
  return unsafeCoerce;
}
export function transform(typeEqualsAIncludeDict) {
  return (v) => unsafeCoerce(v);
}
export const unsafeCoerce = $foreign["unsafeCoerce"];
export const typeEquals = {};
export const test = unsafeCoerce({
  x: 42 | 0,
  y: "life",
  z: false
});
