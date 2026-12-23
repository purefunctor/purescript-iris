export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
function $super(dictionary) {
  return dictionary.super;
}
export function sub(dictionary) {
  return dictionary.sub;
}
export function superBox(superADict) {
  return { super: ($box) => {
    if ($box.tag === "Box") {
      const { _1: value } = $box;
      return /* @__PURE__ */ $super(superADict)(value);
    } else {
      throw new Error("Pattern match failure");
    }
  } };
}
export function subBox(superADict) {
  return {
    Super0: () => /* @__PURE__ */ superBox(superADict),
    sub: ($box) => {
      if ($box.tag === "Box") {
        const { _1: value } = $box;
        return /* @__PURE__ */ $super(superADict)(value);
      } else {
        throw new Error("Pattern match failure");
      }
    }
  };
}
export const superInt = { super: (value) => value };
export { $super as "super" };
