export const Proxy = "Proxy";
export function base(dictionary) {
  return dictionary.base;
}
export function chain(dictionary) {
  return dictionary.chain;
}
export function chainZero(baseValueDict) {
  return { chain: /* @__PURE__ */ base(baseValueDict) };
}
export function chainNext(addPreviousCurrentDict) {
  return (chainValuePreviousDict) => {
    return { chain: 0 | 0 };
  };
}
export function chainValue(chainValueNumberDict) {
  return ($proxy) => ($proxy$1) => /* @__PURE__ */ chain(chainValueNumberDict);
}
export function useTwice(baseValueDict) {
  return (proxy) => {
    const chainZeroDict = { chain: /* @__PURE__ */ base(baseValueDict) };
    return [0 | 0, 0 | 0];
  };
}
export const baseInt = { base: 42 | 0 };
export const result = [0 | 0, 0 | 0];
