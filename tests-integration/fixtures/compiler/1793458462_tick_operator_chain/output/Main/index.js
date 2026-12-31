import "../Control.Category/index.js";
function $function(left) {
  return ($int) => {
    return left;
  };
}
export function x(value) {
  return value;
}
export { $function as "function" };
