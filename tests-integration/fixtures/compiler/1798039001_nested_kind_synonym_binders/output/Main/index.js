export const Same = "Same";
export const DifferentKinds = ($value0) => ({
  tag: "DifferentKinds",
  _1: $value0
});
export const SameKinds = ($value0) => ($value1) => ({
  tag: "SameKinds",
  _1: $value0,
  _2: $value1
});
