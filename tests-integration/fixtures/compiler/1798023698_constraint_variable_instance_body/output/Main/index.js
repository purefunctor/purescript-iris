export const Dict = ($value0) => ({
  tag: "Dict",
  _1: $value0
});
export function name(dictionary) {
  return dictionary.name;
}
export function nameDict(dictionary) {
  return { name: ($dict) => {
    if ($dict.tag === "Dict") {
      const { _1: inner } = $dict;
      return /* @__PURE__ */ inner(dictionary);
    } else {
      throw new Error("Pattern match failure");
    }
  } };
}
