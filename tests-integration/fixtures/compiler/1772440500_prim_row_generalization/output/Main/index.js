import * as $foreign from "./foreign.js";
export function merge(unionR1R2R3Dict) {
  return (nubR3R4Dict) => {
    return ($record) => ($record$1) => unsafeCoerce({});
  };
}
export function a(nubRowR4Dict) {
  return /* @__PURE__ */ merge({})(nubRowR4Dict)({ a: 123 | 0 });
}
export function fromUnion(unionR1R2R3Dict) {
  return ($record) => unsafeCoerce(0 | 0);
}
export function test(unionR1R2R3Dict) {
  return /* @__PURE__ */ fromUnion(unionR1R2R3Dict);
}
export function chainedUnion(unionR1R2R3Dict) {
  return (unionR3R4R5Dict) => {
    return ($record) => unsafeCoerce({});
  };
}
export function testChained(unionR2R4Dict) {
  return /* @__PURE__ */ chainedUnion({})({})({ x: 1 | 0 });
}
export function multiMerge(unionR1R2R3Dict) {
  return (nubR3R4Dict) => {
    return (unionR4R5R6Dict) => {
      return ($record) => ($record$1) => unsafeCoerce({});
    };
  };
}
export function testMulti1(unionR4R5R6Dict) {
  return (nubRowR4Dict) => {
    return /* @__PURE__ */ multiMerge({})(nubRowR4Dict)(unionR4R5R6Dict)({ a: 1 | 0 });
  };
}
export function testMulti2(nubRowR4Dict) {
  return (unionR4RowR6Dict) => {
    return /* @__PURE__ */ multiMerge({})(nubRowR4Dict)(unionR4RowR6Dict)({ a: 1 | 0 })({ b: 2 | 0 });
  };
}
export const unsafeCoerce = $foreign["unsafeCoerce"];
export const $closed0 = /* @__PURE__ */ fromUnion({});
export const b = /* @__PURE__ */ a({})({ b: 123 | 0 });
