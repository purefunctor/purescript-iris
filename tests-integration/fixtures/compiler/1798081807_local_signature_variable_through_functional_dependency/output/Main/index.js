import * as Data_Unit from "../Data.Unit/index.js";
export function convert(dictionary) {
  return dictionary.convert;
}
export const same = { convert: (value) => value };
export const functionalDependency = /* @__PURE__ */ (() => {
  return () => {
    let cell = "Nothing";
    const write = (value) => {
      const $value = {
        tag: "Just",
        _1: /* @__PURE__ */ convert(same)(value)
      };
      return () => {
        cell = $value;
        return Data_Unit.unit;
      };
    };
    const $action = write(1 | 0);
    const $unit = $action();
    return write("text")();
  };
})();
