export function firstClass(value) {
  return value;
}
export const direct = 42 | 0;
export const indirect = /* @__PURE__ */ firstClass(43 | 0);
