export const Proxy = "Proxy";
export const Data = ($value0) => ($value1) => ({
  tag: "Data",
  _1: $value0,
  _2: $value1
});
export const Phantom = ($value0) => ({
  tag: "Phantom",
  _1: $value0
});
export const Erased = ($value0) => ({
  tag: "Erased",
  _1: $value0
});
