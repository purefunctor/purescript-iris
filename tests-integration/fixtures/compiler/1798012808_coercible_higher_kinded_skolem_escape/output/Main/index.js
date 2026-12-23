export const Proxy = "Proxy";
export const Shared = ($value0) => ({
  tag: "Shared",
  _1: $value0
});
export const Holder = ($value0) => ($value1) => ({
  tag: "Holder",
  _1: $value0,
  _2: $value1
});
export function make($proxy) {
  return {
    tag: "Holder",
    _1: {
      tag: "Shared",
      _1: (x) => x
    },
    _2: {
      tag: "Shared",
      _1: (x$1) => x$1
    }
  };
}
export function escaping(proxy) {
  return make(proxy);
}
export function solvable(proxy) {
  return make(proxy);
}
export function constrained(coercibleHolderConstantXHolderDict) {
  return ($z) => 0 | 0;
}
export function consume(f) {
  return (n) => {
    return f(n);
  };
}
export const escapingInfix = consume(constrained)(0 | 0);
