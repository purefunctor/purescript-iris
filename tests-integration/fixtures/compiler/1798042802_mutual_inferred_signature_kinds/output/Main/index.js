export const Proxy = "Proxy";
export const Left = ($value0) => ($value1) => ({
  tag: "Left",
  _1: $value0,
  _2: $value1
});
export const Right = ($value0) => ($value1) => ({
  tag: "Right",
  _1: $value0,
  _2: $value1
});
export function first(dictionary) {
  return dictionary.first;
}
export function second(dictionary) {
  return dictionary.second;
}
