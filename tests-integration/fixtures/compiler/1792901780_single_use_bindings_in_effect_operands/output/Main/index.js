import * as Control_Category from "../Control.Category/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function nestedBind(left) {
  return (right) => {
    const total = left + right | 0;
    const $value = Data_Unit.unit;
    return () => {
      let value;
      value = total;
      return value;
    };
  };
}
export function nestedMap(left) {
  return (right) => {
    const total = left + right | 0;
    const $value = Data_Unit.unit;
    return () => {
      let $value$1;
      $value$1 = total;
      return categoryFunctionDictIdentity($value$1);
    };
  };
}
export function nestedApply(left) {
  return (right) => {
    const total = left + right | 0;
    const $value = Data_Unit.unit;
    return () => {
      const $function = categoryFunctionDictIdentity;
      let $argument;
      $argument = total;
      return $function($argument);
    };
  };
}
const categoryFunctionDictIdentity = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
