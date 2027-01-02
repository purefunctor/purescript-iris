import * as $foreign from "./foreign.js";
export const Tuple = ($value0) => ($value1) => ({
  tag: "Tuple",
  _1: $value0,
  _2: $value1
});
export const pure = $foreign["pure"];
export const map = $foreign["map"];
export const apply = $foreign["apply"];
export const zero = pure(1 | 0);
export const zeroWithLet = (() => {
  const value = 1 | 0;
  return pure(value);
})();
export const one = map((value) => value)(pure(1 | 0));
export const multiple = apply(map((first) => (second) => ({
  tag: "Tuple",
  _1: first,
  _2: second
}))(pure(1 | 0)))(pure("two"));
export const discarded = apply(map(($int) => (value) => value)(pure(1 | 0)))(pure("kept"));
export const withLet = (() => {
  return apply(map((first) => {
    return (second) => {
      const next = first;
      return {
        tag: "Tuple",
        _1: next,
        _2: second
      };
    };
  })(pure(1 | 0)))(pure(2 | 0));
})();
export const nested = map((value) => value)(map((inner) => inner)(pure(1 | 0)));
