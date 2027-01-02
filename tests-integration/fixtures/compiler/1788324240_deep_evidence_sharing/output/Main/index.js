import * as $foreign from "./foreign.js";
export const Proxy = "Proxy";
export function chain(dictionary) {
  return dictionary.chain;
}
export function chainNext(chainPreviousDict) {
  return { chain: observe(chain(chainPreviousDict)) };
}
export function pair(dictionary) {
  return dictionary.pair;
}
export function pairInstance(chainNumberDict) {
  return (chainNumberDict$1) => {
    return { pair: ($proxy) => chain(chainNumberDict$1) };
  };
}
export const observe = $foreign["observe"];
export const chainZero = { chain: 0 | 0 };
export const result = observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(observe(0 | 0))))))))))))))))))))))))))))))))))))))));
