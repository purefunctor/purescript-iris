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
export const result = (() => {
  const chainNextDict = chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainZero)))))))))))))))))))))))))))))));
  const chainNextDict$1 = chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNext(chainNextDict)))))))));
  const $result = pairInstance(chainNextDict$1)(chainNextDict$1);
  return pair($result)("Proxy");
})();
