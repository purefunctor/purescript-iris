export function first(dictionary) {
  return dictionary.first;
}
export function second(dictionary) {
  return dictionary.second;
}
export function both($a) {
  return (secondBDict) => (b) => /* @__PURE__ */ second(secondBDict)(b);
}
export function prefix(firstADict) {
  return (secondBDict) => {
    return (x) => (y) => /* @__PURE__ */ both(/* @__PURE__ */ first(firstADict)(x))(secondBDict)(y);
  };
}
export function operator(firstADict) {
  return (secondBDict) => {
    return (x) => (y) => /* @__PURE__ */ both(/* @__PURE__ */ first(firstADict)(x))(secondBDict)(y);
  };
}
