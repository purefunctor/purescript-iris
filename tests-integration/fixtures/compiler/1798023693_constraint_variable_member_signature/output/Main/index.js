export const Dict = "Dict";
export function value(dictionary) {
  return dictionary.value;
}
export function handle(dictionary) {
  return dictionary.handle;
}
export function run(dictionary) {
  return dictionary.run;
}
export const valueInt = { value: 42 | 0 };
export const handlerInt = { handle: (dictionary) => (n) => ($dict) => n };
export const test = /* @__PURE__ */ handle(handlerInt)(valueInt)(7 | 0)("Dict");
export const run1 = { run: (dictionary) => ($dict) => 4 | 0 };
export const testRun = /* @__PURE__ */ run(run1)(valueInt)("Dict");
