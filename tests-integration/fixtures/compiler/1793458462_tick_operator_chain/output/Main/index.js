import * as Control_Category from "../Control.Category/index.js";
function $function(left) {
  return ($int) => {
    return left;
  };
}
export function x(value) {
  return /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn)(value);
}
export { $function as "function" };
