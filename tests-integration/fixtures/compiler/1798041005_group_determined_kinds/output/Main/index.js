export const Proxy = "Proxy";
export const Bound = ($value0) => ($value1) => ({
  tag: "Bound",
  _1: $value0,
  _2: $value1
});
export const Shared = ($value0) => ({
  tag: "Shared",
  _1: $value0
});
export const Annotated = ($value0) => ({
  tag: "Annotated",
  _1: $value0
});
export const Parameter = ($value0) => ({
  tag: "Parameter",
  _1: $value0
});
export const Applied = ($value0) => ($value1) => ({
  tag: "Applied",
  _1: $value0,
  _2: $value1
});
export const Argument = ($value0) => ({
  tag: "Argument",
  _1: $value0
});
export const Constrained = ($value0) => ({
  tag: "Constrained",
  _1: $value0
});
export function member(dictionary) {
  return dictionary.member;
}
