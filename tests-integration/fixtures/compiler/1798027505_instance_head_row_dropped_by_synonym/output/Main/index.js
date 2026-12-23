export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function direct(dictionary) {
  return dictionary.direct;
}
export function aliased(dictionary) {
  return dictionary.aliased;
}
export function inside(dictionary) {
  return dictionary.inside;
}
export const directDropRow = { direct: (value) => value };
export const aliasedDropLabelled = { aliased: (value) => value };
export const insideBoxDropRow = /* @__PURE__ */ (() => {
  return { inside: ($box) => {
    if ($box.tag === "Box") {
      const { _1: value } = $box;
      return value;
    } else {
      throw new Error("Pattern match failure");
    }
  } };
})();
export const test = [
  /* @__PURE__ */ direct(directDropRow)(1 | 0),
  /* @__PURE__ */ aliased(aliasedDropLabelled)(2 | 0),
  /* @__PURE__ */ inside(insideBoxDropRow)({
    tag: "Box",
    _1: 3 | 0
  })
];
