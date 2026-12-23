export const Proxy = "Proxy";
export const Leaf = ($value0) => ({
  tag: "Leaf",
  _1: $value0
});
export const Node = ($value0) => ({
  tag: "Node",
  _1: $value0
});
export const Nil = "Nil";
export const Cons = ($value0) => ($value1) => ({
  tag: "Cons",
  _1: $value0,
  _2: $value1
});
