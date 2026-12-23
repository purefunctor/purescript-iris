export const Nil = "Nil";
export const Cons = ($value0) => ($value1) => ($value2) => ({
  tag: "Cons",
  _1: $value0,
  _2: $value1,
  _3: $value2
});
export const Even = ($value0) => ($value1) => ({
  tag: "Even",
  _1: $value0,
  _2: $value1
});
export const Odd = ($value0) => ({
  tag: "Odd",
  _1: $value0
});
export const One = "One";
export const list = {
  tag: "Cons",
  _1: 0 | 0,
  _2: "Nil",
  _3: {
    tag: "Cons",
    _1: 1 | 0,
    _2: "Nil",
    _3: "Nil"
  }
};
export const even = {
  tag: "Even",
  _1: 0 | 0,
  _2: {
    tag: "Odd",
    _1: {
      tag: "Even",
      _1: 1 | 0,
      _2: "One"
    }
  }
};
