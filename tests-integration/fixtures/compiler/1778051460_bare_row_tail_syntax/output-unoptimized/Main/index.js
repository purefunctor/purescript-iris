export function bareTail($opts) {
  return 1 | 0;
}
export function plainTail($opts) {
  return 2 | 0;
}
export function recordTail($record) {
  return 3 | 0;
}
export const withBareTail = /* @__PURE__ */ bareTail({ option: 1 | 0 });
export const withPlainTail = /* @__PURE__ */ plainTail({ option: 1 | 0 });
export const withRecordTail = /* @__PURE__ */ recordTail({ option: 1 | 0 });
