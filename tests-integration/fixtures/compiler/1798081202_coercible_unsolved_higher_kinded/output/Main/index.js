export const Shared = ($value0) => ({
  tag: "Shared",
  _1: $value0
});
export const Holder = ($value0) => ($value1) => ({
  tag: "Holder",
  _1: $value0,
  _2: $value1
});
export function make(x) {
  return {
    tag: "Holder",
    _1: x,
    _2: x
  };
}
export function hold($holder) {
  if ($holder.tag === "Holder") {
    const { _1: x, _2: y } = $holder;
    return {
      tag: "Holder",
      _1: x,
      _2: y
    };
  } else {
    throw new Error("Pattern match failure");
  }
}
export function unsolvedArgument(coercibleXSharedDict) {
  return (x) => make(x);
}
export function unsolvedConstructor(coercibleFVaryingDict) {
  return (x) => hold(x);
}
export function solvedLater(x) {
  return hold(x);
}
