export const Proxy = "Proxy";
export const Some = ($value0) => ($value1) => ({
  tag: "Some",
  _1: $value0,
  _2: $value1
});
export function value(dictionary) {
  return dictionary.value;
}
export function order(dictionary) {
  return dictionary.order;
}
export function make($proxy) {
  return (use) => {
    return (a) => {
      return {
        tag: "Some",
        _1: (dictionary) => /* @__PURE__ */ use(dictionary),
        _2: a
      };
    };
  };
}
export function name(dictionary) {
  return dictionary.name;
}
export function nameSome(orderADict) {
  return (dictionary) => {
    return (valueADict) => {
      return { name: ($some) => {
        if ($some.tag === "Some") {
          const { _1: use, _2: a } = $some;
          return /* @__PURE__ */ use(dictionary)(a);
        } else {
          throw new Error("Pattern match failure");
        }
      } };
    };
  };
}
export function useGiven(dictionary) {
  return (some) => /* @__PURE__ */ name(/* @__PURE__ */ nameSome(orderInt)(dictionary)(valueInt))(some);
}
export const valueInt = { value: (n) => n };
export const orderInt = { order: ($int) => 5 | 0 };
export const fromInstance = /* @__PURE__ */ name(/* @__PURE__ */ nameSome(orderInt)(valueInt)(valueInt))(make("Proxy")((valueIntDict) => /* @__PURE__ */ value(valueIntDict))(7 | 0));
export const fromGiven = /* @__PURE__ */ useGiven(valueInt)(make("Proxy")((valueIntDict) => /* @__PURE__ */ value(valueIntDict))(8 | 0));
