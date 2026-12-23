export function equation($maybe) {
  if ($maybe.tag === "Just") {
    return 1 | 0;
  }
  return 2 | 0;
}
export const casePattern = /* @__PURE__ */ (() => {
  if ("Nothing".tag === "Just") {
    return 1 | 0;
  }
  return 2 | 0;
})();
export const mixed = (() => {
  if ("Nothing".tag === "Just") {
    return 1 | 0;
  }
  if ("Nothing".tag === "Just") {
    return 2 | 0;
  }
  if ("Nothing" === "Nothing") {
    return 3 | 0;
  }
  throw new Error("Pattern match failure");
})();
