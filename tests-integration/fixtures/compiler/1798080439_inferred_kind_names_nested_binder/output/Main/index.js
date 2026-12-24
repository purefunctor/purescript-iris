export const Proxy = "Proxy";
export const AppliedEnd = "AppliedEnd";
export const Applied = ($value0) => ({
  tag: "Applied",
  _1: $value0
});
export const UnscopedEnd = "UnscopedEnd";
export const Unscoped = ($value0) => ({
  tag: "Unscoped",
  _1: $value0
});
export const Use = ($value0) => ({
  tag: "Use",
  _1: $value0
});
export const EscapingEnd = "EscapingEnd";
export const Escaping = ($value0) => ({
  tag: "Escaping",
  _1: $value0
});
export const InKindEnd = "InKindEnd";
export const InKind = ($value0) => ({
  tag: "InKind",
  _1: $value0
});
export const LaterBinderEnd = "LaterBinderEnd";
export const LaterBinder = ($value0) => ({
  tag: "LaterBinder",
  _1: $value0
});
export const RepeatedEnd = "RepeatedEnd";
export const Repeated = ($value0) => ({
  tag: "Repeated",
  _1: $value0
});
export const KeptEnd = "KeptEnd";
export const Kept = ($value0) => ({
  tag: "Kept",
  _1: $value0
});
export const Same = "Same";
export const WrittenLaterEnd = "WrittenLaterEnd";
export const WrittenLater = ($value0) => ($value1) => ({
  tag: "WrittenLater",
  _1: $value0,
  _2: $value1
});
export const InferredLaterEnd = "InferredLaterEnd";
export const InferredLater = ($value0) => ($value1) => ({
  tag: "InferredLater",
  _1: $value0,
  _2: $value1
});
export const WrittenNestedEnd = "WrittenNestedEnd";
export const WrittenNested = ($value0) => ({
  tag: "WrittenNested",
  _1: $value0
});
export function member(dictionary) {
  return dictionary.member;
}
