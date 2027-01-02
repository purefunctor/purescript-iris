import * as Control_Category from "../Control.Category/index.js";
import * as Data_Array from "../Data.Array/index.js";
export function every(f) {
  return (xs) => {
    return (ys) => {
      return Data_Array.all(Control_Category.identity(Control_Category.categoryFn))(Data_Array.zipWith(f)(xs)(ys));
    };
  };
}
export function some(f) {
  return (xs) => {
    return (ys) => {
      return Data_Array.any((x) => x)(Data_Array.zipWith(f)(xs)(ys));
    };
  };
}
export function custom(p) {
  return (f) => {
    return (xs) => {
      return (ys) => {
        return Data_Array.all(p)(Data_Array.zipWith(f)(xs)(ys));
      };
    };
  };
}
