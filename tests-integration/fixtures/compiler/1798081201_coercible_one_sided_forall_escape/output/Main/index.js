export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Wrap = ($value0) => ({
  tag: "Wrap",
  _1: $value0
});
export const Holder = ($value0) => ($value1) => ({
  tag: "Holder",
  _1: $value0,
  _2: $value1
});
export function box(f) {
  return {
    tag: "Box",
    _1: { f }
  };
}
export function wrap(f) {
  return {
    tag: "Wrap",
    _1: {
      tag: "Box",
      _1: { f }
    }
  };
}
export function hold(f) {
  return {
    tag: "Holder",
    _1: {
      tag: "Box",
      _1: { f }
    },
    _2: {
      tag: "Box",
      _1: { f }
    }
  };
}
export function escapingNominal(f) {
  return box(f);
}
export function escapingRepresentational(f) {
  return wrap(f);
}
export function escapingHigherKinded(f) {
  return hold(f);
}
export function solvable(f) {
  return box(f);
}
