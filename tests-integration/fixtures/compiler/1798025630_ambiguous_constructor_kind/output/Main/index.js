export const Proxy = "Proxy";
export const First = ($value0) => ({
  tag: "First",
  _1: $value0
});
export const Second = ($value0) => ($value1) => ({
  tag: "Second",
  _1: $value0,
  _2: $value1
});
export const Generalised = ($value0) => ({
  tag: "Generalised",
  _1: $value0
});
export const Annotated = ($value0) => ($value1) => ({
  tag: "Annotated",
  _1: $value0,
  _2: $value1
});
export const Quantified = ($value0) => ({
  tag: "Quantified",
  _1: $value0
});
