export const Tagged = ($value0) => ({
  tag: "Tagged",
  _1: $value0
});
export function read(dictionary) {
  return dictionary.read;
}
export function readTaggedFunctionTypeTypeArray(readADict) {
  return { read: ($tagged) => {
    if ($tagged.tag === "Tagged") {
      const { _1: value } = $tagged;
      return /* @__PURE__ */ read(readADict)(value);
    } else {
      throw new Error("Pattern match failure");
    }
  } };
}
export function readAny(dictionary) {
  return dictionary.readAny;
}
export const readTaggedIntSymbol = /* @__PURE__ */ (() => {
  return { read: ($tagged) => {
    if ($tagged.tag === "Tagged") {
      const { _1: value } = $tagged;
      return value;
    } else {
      throw new Error("Pattern match failure");
    }
  } };
})();
export const readAnyTaggedInt = /* @__PURE__ */ (() => {
  return { readAny: ($tagged) => {
    if ($tagged.tag === "Tagged") {
      const { _1: value } = $tagged;
      return value;
    } else {
      throw new Error("Pattern match failure");
    }
  } };
})();
export const nested = /* @__PURE__ */ read(/* @__PURE__ */ readTaggedFunctionTypeTypeArray(readTaggedIntSymbol))({
  tag: "Tagged",
  _1: {
    tag: "Tagged",
    _1: 0 | 0
  }
});
export const partial = /* @__PURE__ */ readAny(readAnyTaggedInt)({
  tag: "Tagged",
  _1: 0 | 0
});
