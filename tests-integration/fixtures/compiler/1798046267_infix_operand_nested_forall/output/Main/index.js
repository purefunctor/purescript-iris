export function keep(dictionary) {
  return dictionary.keep;
}
export function apply($function) {
  return (value) => {
    return $function(true)(value);
  };
}
export function keepSecond(keepBDict) {
  return ($a) => (value) => /* @__PURE__ */ keep(keepBDict)(0 | 0)(value);
}
export const keep1 = { keep: ($int) => (value) => value };
export const result = apply(/* @__PURE__ */ keepSecond(keep1))(7 | 0);
