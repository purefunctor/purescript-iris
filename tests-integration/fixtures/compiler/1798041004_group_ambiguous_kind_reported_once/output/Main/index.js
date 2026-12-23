export const Proxy = "Proxy";
export const First = ($value0) => ($value1) => ({
  tag: "First",
  _1: $value0,
  _2: $value1
});
export const Second = ($value0) => ($value1) => ({
  tag: "Second",
  _1: $value0,
  _2: $value1
});
export const Phantom = ($value0) => ({
  tag: "Phantom",
  _1: $value0
});
