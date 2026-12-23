export const Proxy = "Proxy";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export const Data = ($value0) => ($value1) => ({
  tag: "Data",
  _1: $value0,
  _2: $value1
});
export const Inferred = ($value0) => ({
  tag: "Inferred",
  _1: $value0
});
export const Uses = ($value0) => ($value1) => ($value2) => ({
  tag: "Uses",
  _1: $value0,
  _2: $value1,
  _3: $value2
});
