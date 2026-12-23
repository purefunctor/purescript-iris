export function determined(dictionary) {
  return dictionary.determined;
}
export const determinedIntS30TypeTypeIntInt = { determined: (value) => ($record) => value };
export const rejectedS30TypeTypeIntInt = {};
export const test = /* @__PURE__ */ determined(determinedIntS30TypeTypeIntInt)(1 | 0)({ x: 1 | 0 });
