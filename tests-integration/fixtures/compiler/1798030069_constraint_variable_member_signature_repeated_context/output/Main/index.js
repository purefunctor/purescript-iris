export const K = "K";
export const Dict = ($value0) => ({
  tag: "Dict",
  _1: $value0
});
export function num(dictionary) {
  return dictionary.num;
}
export function make($k) {
  return (x) => {
    return {
      tag: "Dict",
      _1: (dictionary) => /* @__PURE__ */ x(dictionary)
    };
  };
}
export function name(dictionary) {
  return dictionary.name;
}
export function nameDict(dictionary) {
  return { name: ($dict) => {
    if ($dict.tag === "Dict") {
      const { _1: x } = $dict;
      return /* @__PURE__ */ x(dictionary);
    } else {
      throw new Error("Pattern match failure");
    }
  } };
}
export const numInt = { num: ($k) => 1 | 0 };
export const test = /* @__PURE__ */ name(/* @__PURE__ */ nameDict(numInt))(make("K")((numIntDict) => /* @__PURE__ */ num(numIntDict)("K")));
