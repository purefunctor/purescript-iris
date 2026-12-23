export const Proxy = "Proxy";
export const Dict = ($value0) => ({
  tag: "Dict",
  _1: $value0
});
export function value(dictionary) {
  return dictionary.value;
}
export function other(dictionary) {
  return dictionary.other;
}
export function make($proxy) {
  return (inner) => {
    return {
      tag: "Dict",
      _1: (dictionary) => /* @__PURE__ */ inner(dictionary)
    };
  };
}
export function run(dictionary) {
  return ($dict) => {
    if ($dict.tag === "Dict") {
      const { _1: inner } = $dict;
      return /* @__PURE__ */ inner(dictionary);
    } else {
      throw new Error("Pattern match failure");
    }
  };
}
export function use(dictionary) {
  return (dict) => /* @__PURE__ */ run(dictionary)(dict);
}
export function useBoth(dictionary) {
  return (dictionary$1) => {
    return (second) => (first) => [/* @__PURE__ */ run(dictionary)(first), /* @__PURE__ */ run(dictionary$1)(second)];
  };
}
export const valueInt = { value: 42 | 0 };
export const otherInt = { other: 7 | 0 };
export const test = /* @__PURE__ */ useBoth(valueInt)(otherInt)(make("Proxy")((otherIntDict) => /* @__PURE__ */ other(otherIntDict)))(make("Proxy")((valueIntDict) => /* @__PURE__ */ value(valueIntDict)));
