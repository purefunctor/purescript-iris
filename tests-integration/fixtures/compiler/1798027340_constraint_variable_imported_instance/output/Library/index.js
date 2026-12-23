export const Dict = ($value0) => ({
  tag: "Dict",
  _1: $value0
});
export const Pair = ($value0) => ($value1) => ($value2) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1,
  _3: $value2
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
export function names(dictionary) {
  return dictionary.names;
}
export function namesPair(dictionary) {
  return (nameADict) => {
    return (dictionary$1) => {
      return { names: ($pair) => {
        if ($pair.tag === "Pair") {
          const { _1: first, _2: a, _3: second } = $pair;
          return [
            /* @__PURE__ */ first(dictionary$1),
            /* @__PURE__ */ name(nameADict)(a),
            /* @__PURE__ */ second(dictionary)
          ];
        } else {
          throw new Error("Pattern match failure");
        }
      } };
    };
  };
}
