export function step(n) {
  if (n > operations.limit) {
    return n;
  } else {
    return operations.step(n + (1 | 0) | 0);
  }
}
export const defaults = {
  step: (n) => n,
  limit: 3 | 0
};
export const operations = /* @__PURE__ */ (() => {
  return {
    ...defaults,
    step
  };
})();
