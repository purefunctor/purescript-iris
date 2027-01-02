import * as Control_Category from "../Control.Category/index.js";
function $function(left) {
  return ($int) => {
    return left;
  };
}
export function x(value) {
  const composeInner = Control_Category.identity(Control_Category.categoryFn);
  const $result = (composeArgument) => $function(composeInner(composeArgument));
  return $result(value)(value);
}
export { $function as "function" };
