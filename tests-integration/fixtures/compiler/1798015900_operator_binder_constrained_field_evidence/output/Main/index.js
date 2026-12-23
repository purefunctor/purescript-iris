export const Needs = ($value0) => ($value1) => ({
  tag: "Needs",
  _1: $value0,
  _2: $value1
});
export function show(dictionary) {
  return dictionary.show;
}
export function concrete($needs) {
  if ($needs.tag === "Needs") {
    const { _1: $function } = $needs;
    return /* @__PURE__ */ $function(showInt);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function given(showADict) {
  return ($needs) => {
    if ($needs.tag === "Needs") {
      const { _1: $function } = $needs;
      return /* @__PURE__ */ $function(showADict);
    } else {
      throw new Error("Pattern match failure");
    }
  };
}
export function annotated(showADict) {
  return ($needs) => {
    if ($needs.tag === "Needs") {
      const { _1: $function, _2: value } = $needs;
      return /* @__PURE__ */ $function(showADict)(value);
    } else {
      throw new Error("Pattern match failure");
    }
  };
}
export const showInt = { show: ($int) => "int" };
export const described = concrete({
  tag: "Needs",
  _1: (showIntDict) => /* @__PURE__ */ show(showIntDict),
  _2: 0 | 0
})(1 | 0);
export const printed = /* @__PURE__ */ annotated(showInt)({
  tag: "Needs",
  _1: (showIntDict) => /* @__PURE__ */ show(showIntDict),
  _2: 1 | 0
});
