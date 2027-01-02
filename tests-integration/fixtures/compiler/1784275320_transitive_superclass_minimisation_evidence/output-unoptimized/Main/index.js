import * as $foreign from "./foreign.js";
export function test(topADict) {
  return (value) => {
    const Middle0Dict = topADict.Middle0();
    const $scrutinee = useTop(topADict)(value);
    const $scrutinee$1 = useMiddle(Middle0Dict)(value);
    return useBottom(Middle0Dict.Bottom0())(value);
  };
}
export const useBottom = $foreign["useBottom"];
export const useMiddle = $foreign["useMiddle"];
export const useTop = $foreign["useTop"];
