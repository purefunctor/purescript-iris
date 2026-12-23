export const Proxy = "Proxy";
export const Nil = "Nil";
export const Data = ($value0) => ({
  tag: "Data",
  _1: $value0
});
export const End = "End";
export const Recursive = ($value0) => ({
  tag: "Recursive",
  _1: $value0
});
export const data_ = {
  tag: "Data",
  _1: "Nil"
};
export const newtype_ = [];
export const recursive = {
  tag: "Recursive",
  _1: "End"
};
