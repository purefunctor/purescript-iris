export const Proxy = "Proxy";
export const Dict = ($value0) => ({
  tag: "Dict",
  _1: $value0
});
export function value(dictionary) {
  return dictionary.value;
}
export function make($proxy) {
  return (inner) => {
    return {
      tag: "Dict",
      _1: (dictionary) => /* @__PURE__ */ inner(dictionary)
    };
  };
}
function $super(dictionary) {
  return dictionary.super;
}
export function superInt(dictionary) {
  return { super: ($dict) => {
    if ($dict.tag === "Dict") {
      const { _1: inner } = $dict;
      return ($int) => {
        return /* @__PURE__ */ inner(dictionary);
      };
    } else {
      throw new Error("Pattern match failure");
    }
  } };
}
export function below(dictionary) {
  return dictionary.below;
}
export function belowInt(dictionary) {
  return {
    Superclass0: () => dictionary,
    Super1: () => /* @__PURE__ */ superInt(dictionary),
    below: ($dict) => (n) => n
  };
}
export function useSuperclass(belowCADict) {
  return (dict) => (a) => /* @__PURE__ */ $super(/* @__PURE__ */ belowCADict.Super1())(dict)(a);
}
export const valueInt = { value: 42 | 0 };
export const test = /* @__PURE__ */ useSuperclass(/* @__PURE__ */ belowInt(valueInt))(make("Proxy")((valueIntDict) => /* @__PURE__ */ value(valueIntDict)))(0 | 0);
export { $super as "super" };
