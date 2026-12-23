export const Phantom = "Phantom";
export const Both = ($value0) => ($value1) => ({
  tag: "Both",
  _1: $value0,
  _2: $value1
});
export const OverSynonym = ($value0) => ({
  tag: "OverSynonym",
  _1: $value0
});
export const OverSaturated = ($value0) => ($value1) => ({
  tag: "OverSaturated",
  _1: $value0,
  _2: $value1
});
export const OverOperator = ($value0) => ({
  tag: "OverOperator",
  _1: $value0
});
