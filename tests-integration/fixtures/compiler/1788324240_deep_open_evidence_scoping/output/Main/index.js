export const Proxy = "Proxy";
export function base(dictionary) {
  return dictionary.base;
}
export function chain(dictionary) {
  return dictionary.chain;
}
export function chainZero(baseValueDict) {
  return { chain: baseValueDict.base };
}
export function chainNext(addPreviousCurrentDict) {
  return (chainValuePreviousDict) => {
    return { chain: 0 | 0 };
  };
}
export function chainValue(chainValueNumberDict) {
  return ($proxy) => ($proxy$1) => chainValueNumberDict.chain;
}
export function useTwice(baseValueDict) {
  return (proxy) => {
    const chain$1 = baseValueDict.base;
    return [0 | 0, 0 | 0];
  };
}
export const baseInt = { base: 42 | 0 };
export const result = [0 | 0, 0 | 0];
