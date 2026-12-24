export const Proxy = "Proxy";
export const End = "End";
export const Recursive = ($value0) => ({
  tag: "Recursive",
  _1: $value0
});
export const LateEnd = "LateEnd";
export const Late = ($value0) => ({
  tag: "Late",
  _1: $value0
});
export const Reference = ($value0) => ({
  tag: "Reference",
  _1: $value0
});
export function member(dictionary) {
  return dictionary.member;
}
