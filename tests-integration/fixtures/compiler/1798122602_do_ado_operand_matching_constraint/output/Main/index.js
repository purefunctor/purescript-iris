export function secret(dictionary) {
  return dictionary.secret;
}
export function plus(value) {
  return (secretDict) => value;
}
export function bind($int) {
  return (next) => {
    return next(1 | 0);
  };
}
export function map($function) {
  return ($int) => {
    return $function(2 | 0);
  };
}
export const bound = bind((secretDict) => /* @__PURE__ */ plus(/* @__PURE__ */ secret(secretDict))(secretDict))((value) => value);
export const mapped = map((value) => value)((secretDict) => /* @__PURE__ */ plus(/* @__PURE__ */ secret(secretDict))(secretDict));
