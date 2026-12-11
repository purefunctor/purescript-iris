import * as $foreign from "./foreign.js";
export function testDiamond(topADict) {
  return (value) => {
    const Left0Dict = /* @__PURE__ */ topADict.Left0();
    const $scrutinee = /* @__PURE__ */ useTop(topADict)(value);
    const $scrutinee$1 = /* @__PURE__ */ useLeft(Left0Dict)(value);
    const $scrutinee$2 = /* @__PURE__ */ useRight(/* @__PURE__ */ topADict.Right1())(value);
    return /* @__PURE__ */ useBottom(/* @__PURE__ */ Left0Dict.Bottom0())(value);
  };
}
export function testShared(leftADict) {
  return (rightADict) => {
    return (value) => {
      const $scrutinee = /* @__PURE__ */ useLeft(leftADict)(value);
      const $scrutinee$1 = /* @__PURE__ */ useRight(rightADict)(value);
      return /* @__PURE__ */ useBottom(/* @__PURE__ */ leftADict.Bottom0())(value);
    };
  };
}
export const useBottom = $foreign["useBottom"];
export const useLeft = $foreign["useLeft"];
export const useRight = $foreign["useRight"];
export const useTop = $foreign["useTop"];
