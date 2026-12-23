export const Proxy = "Proxy";
export function prefixToOperator(value) {
  return value;
}
export function operatorToOperator(value) {
  return value;
}
export function variable(value) {
  return value;
}
export function member(dictionary) {
  return dictionary.member;
}
export function viaInstance(value) {
  return /* @__PURE__ */ member(memberSolveFunctionArrowProxy)(value);
}
export const memberSolveFunctionArrowProxy = { member: ($solve) => 0 | 0 };
