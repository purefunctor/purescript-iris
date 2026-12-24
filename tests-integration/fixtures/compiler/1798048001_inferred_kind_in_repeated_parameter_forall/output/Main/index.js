export const Proxy = "Proxy";
export const End = "End";
export const Data = ($value0) => ({
  tag: "Data",
  _1: $value0
});
export const LateEnd = "LateEnd";
export const Late = ($value0) => ({
  tag: "Late",
  _1: $value0
});
export function member(dictionary) {
  return dictionary.member;
}
