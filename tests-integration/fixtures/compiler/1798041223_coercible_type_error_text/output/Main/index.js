export const Box = "Box";
export function coercible(coercibleABDict) {
  return ($a) => ($b) => 1 | 0;
}
export const main = /* @__PURE__ */ coercible({})("Box")("Box");
