import * as Library from "../Library/index.js";
export const Proxy = "Proxy";
export function first(dictionary) {
  return dictionary.first;
}
export function second(dictionary) {
  return dictionary.second;
}
export function third(dictionary) {
  return dictionary.third;
}
export function makePair($proxy) {
  return ($proxy$1) => {
    return ($proxy$2) => {
      return (c) => {
        return (d) => {
          return (e) => {
            return {
              tag: "Pair",
              _1: (dictionary) => /* @__PURE__ */ c(dictionary),
              _2: {
                tag: "Dict",
                _1: (dictionary$1) => /* @__PURE__ */ d(dictionary$1)
              },
              _3: (dictionary$2) => /* @__PURE__ */ e(dictionary$2)
            };
          };
        };
      };
    };
  };
}
export function useGiven(dictionary) {
  return (dictionary$1) => {
    return (dictionary$2) => {
      return (value) => /* @__PURE__ */ Library.names(/* @__PURE__ */ Library.namesPair(dictionary$2)(/* @__PURE__ */ Library.nameDict(dictionary$1))(dictionary))(value);
    };
  };
}
export const firstInt = { first: 1 | 0 };
export const secondInt = { second: 2 | 0 };
export const thirdInt = { third: 3 | 0 };
export const pair = makePair("Proxy")("Proxy")("Proxy")((firstIntDict) => /* @__PURE__ */ first(firstIntDict))((secondIntDict) => /* @__PURE__ */ second(secondIntDict))((thirdIntDict) => /* @__PURE__ */ third(thirdIntDict));
export const fromInstance = /* @__PURE__ */ Library.names(/* @__PURE__ */ Library.namesPair(thirdInt)(/* @__PURE__ */ Library.nameDict(secondInt))(firstInt))(pair);
export const fromGiven = /* @__PURE__ */ useGiven(firstInt)(secondInt)(thirdInt)(pair);
