export function secret(dictionary) {
  return dictionary.secret;
}
export function plus(value) {
  return (secretDict) => value;
}
export function ignore($int) {
  return (value) => {
    return value;
  };
}
export const application = ignore((secretDict) => /* @__PURE__ */ plus(/* @__PURE__ */ secret(secretDict))(secretDict))(2 | 0);
export const binding = /* @__PURE__ */ (() => {
  return ignore((secretDict) => {
    const value = plus(/* @__PURE__ */ secret(secretDict));
    const $result = plus(/* @__PURE__ */ value(secretDict));
    return /* @__PURE__ */ $result(secretDict);
  })(3 | 0);
})();
