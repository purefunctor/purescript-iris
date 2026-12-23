export const Swapped = "Swapped";
export function number(dictionary) {
  return dictionary.number;
}
export function pick(dictionary) {
  return dictionary.pick;
}
export const numberInt = { number: ($int) => 1 | 0 };
export const numberBoolean = { number: ($boolean) => 2 | 0 };
export const pickerSwapped = { pick: (numberBDict) => (numberADict) => ($swapped) => (a) => (b) => [/* @__PURE__ */ number(numberADict)(a), /* @__PURE__ */ number(numberBDict)(b)] };
export const swapped = /* @__PURE__ */ pick(pickerSwapped)(numberInt)(numberBoolean)("Swapped")(0 | 0)(true);
