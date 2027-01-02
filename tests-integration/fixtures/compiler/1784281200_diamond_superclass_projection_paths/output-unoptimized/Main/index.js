import * as $foreign from "./foreign.js";
export function testDiamond(topADict) {
  return (value) => {
    const Left0Dict = topADict.Left0();
    const $scrutinee = useTop(topADict)(value);
    const $scrutinee$1 = useLeft(Left0Dict)(value);
    const $scrutinee$2 = useRight(topADict.Right1())(value);
    return useBottom(Left0Dict.Bottom0())(value);
  };
}
export function testShared(leftADict) {
  return (rightADict) => {
    return (value) => {
      const $scrutinee = useLeft(leftADict)(value);
      const $scrutinee$1 = useRight(rightADict)(value);
      return useBottom(leftADict.Bottom0())(value);
    };
  };
}
export const useBottom = $foreign["useBottom"];
export const useLeft = $foreign["useLeft"];
export const useRight = $foreign["useRight"];
export const useTop = $foreign["useTop"];
