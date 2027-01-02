export const Proxy = "Proxy";
export function base(dictionary) {
  return dictionary.base;
}
export function chain(dictionary) {
  return dictionary.chain;
}
export function chainZero(baseValueDict) {
  return { chain: base(baseValueDict) };
}
export function chainNext(addPreviousCurrentDict) {
  return (chainValuePreviousDict) => {
    return { chain: 0 | 0 };
  };
}
export function chainValue(chainValueNumberDict) {
  return ($proxy) => ($proxy$1) => chain(chainValueNumberDict);
}
export function useTwice(baseValueDict) {
  return (proxy) => {
    const chainZeroDict = chainZero(baseValueDict);
    const chainNextDict = chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainZeroDict)))))))))))))))))))))))))))))));
    const chainNextDict$1 = chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNextDict))))))))))))))))))))))))))))))));
    const $result = chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNextDict$1)))))));
    const $element = chainValue($result)(proxy)("Proxy");
    const chainNextDict$2 = chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainZeroDict)))))))))))))))))))))))))))))));
    const chainNextDict$3 = chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNextDict$2))))))))))))))))))))))))))))))));
    const $result$1 = chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNext({})(chainNextDict$3)))))));
    return [$element, chainValue($result$1)(proxy)("Proxy")];
  };
}
export const baseInt = { base: 42 | 0 };
export const result = useTwice(baseInt)("Proxy");
