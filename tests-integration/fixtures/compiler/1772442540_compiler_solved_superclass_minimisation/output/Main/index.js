import * as $foreign from "./foreign.js";
export function useMerge(mergeR1R2R3Dict) {
  return ($proxy) => ($record) => ($record$1) => unsafeCoerce(0 | 0);
}
export function useUnion(unionR1R2R3Dict) {
  return ($proxy) => ($record) => ($record$1) => unsafeCoerce(0 | 0);
}
export function testMin(mergeR1R2R3Dict) {
  return (p) => {
    return (r1) => {
      return (r2) => {
        const value = unsafeCoerce(0 | 0);
        const unionR1R2R3Dict = /* @__PURE__ */ mergeR1R2R3Dict.Union0();
        return unsafeCoerce(0 | 0);
      };
    };
  };
}
export const unsafeCoerce = $foreign["unsafeCoerce"];
