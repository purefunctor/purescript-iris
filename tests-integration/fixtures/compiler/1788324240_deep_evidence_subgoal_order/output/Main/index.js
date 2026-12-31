import * as $foreign from "./foreign.js";
export function left(dictionary) {
  return dictionary.left;
}
export function leftZero(seedDict) {
  return { left: observe("left") };
}
export function leftNext(addPreviousCurrentDict) {
  return (leftPreviousDict) => {
    return { left: 0 | 0 };
  };
}
export function right(dictionary) {
  return dictionary.right;
}
export function rightZero(seedDict) {
  return { right: observe("right") };
}
export function rightNext(addPreviousCurrentDict) {
  return (rightPreviousDict) => {
    return { right: 0 | 0 };
  };
}
export function combined(dictionary) {
  return dictionary.combined;
}
export function combinedInstance(leftDict) {
  return (rightDict) => {
    return { combined: 0 | 0 };
  };
}
export const observe = $foreign["observe"];
export const seed = {};
export const result = /* @__PURE__ */ (() => {
  const leftNextDict = leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftNext({})(leftZero(seed)))))))))))))))))))))))))))))));
  const leftNextDict$1 = { left: 0 | 0 };
  const rightNextDict = rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightNext({})(rightZero(seed)))))))))))))))))))))))))))))));
  const $result = { combined: 0 | 0 };
  return /* @__PURE__ */ combined($result);
})();
