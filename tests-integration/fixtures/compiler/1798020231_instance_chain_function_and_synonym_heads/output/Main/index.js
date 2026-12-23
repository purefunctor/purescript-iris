export function name(dictionary) {
  return dictionary.name;
}
export const nameCount = { name: ($count) => "Count" };
export const nameList = { name: ($list) => "List" };
export const nameFunctionInt = { name: ($function) => "(->) Int" };
export const nameFunctionChar = { name: ($function) => "Char ->" };
export const name1 = { name: ($a) => "other" };
export const count = /* @__PURE__ */ name(nameCount)(1 | 0);
export const list = /* @__PURE__ */ name(nameList)([1 | 0]);
export const prefixArrow = /* @__PURE__ */ name(nameFunctionInt)((n) => n);
export const infixArrow = /* @__PURE__ */ name(nameFunctionChar);
export const other = /* @__PURE__ */ name(name1)("string");
