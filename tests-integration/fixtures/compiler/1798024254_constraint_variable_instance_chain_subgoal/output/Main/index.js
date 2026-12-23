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
export function useGiven(dictionary) {
  return (dict) => /* @__PURE__ */ name(/* @__PURE__ */ nameDict(dictionary))(dict);
}
export const valueInt = { value: 42 | 0 };
export const nameInt = { name: (n) => n };
export const name1 = { name: ($a) => 0 | 0 };
export const fromInstance = [
  /* @__PURE__ */ name(nameInt)(1 | 0),
  /* @__PURE__ */ name(/* @__PURE__ */ nameDict(valueInt))(make("Proxy")((valueIntDict) => /* @__PURE__ */ value(valueIntDict))),
  /* @__PURE__ */ name(name1)("other")
];
export const fromGiven = /* @__PURE__ */ useGiven(valueInt)(make("Proxy")((valueIntDict) => /* @__PURE__ */ value(valueIntDict)));
