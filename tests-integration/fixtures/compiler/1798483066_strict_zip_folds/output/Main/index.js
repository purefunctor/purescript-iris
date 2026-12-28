import * as Control_Category from "../Control.Category/index.js";
import "../Data.Array/index.js";
import { allImpl as Data_Array_allImpl, anyImpl as Data_Array_anyImpl, zipWithImpl as Data_Array_zipWithImpl } from "../Data.Array/foreign.js";
export function every(f) {
  return (xs) => {
    return (ys) => {
      Data_Array_allImpl;
      /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
      Data_Array_zipWithImpl;
      const $combine = f;
      const $left = xs;
      const $right = ys;
      const $length = $left.length < $right.length ? $left.length : $right.length;
      let $result = true;
      for (let $index = 0; $index < $length; $index++) {
        if (!$combine($left[$index])($right[$index])) {
          $result = false;
        }
      }
      return $result;
    };
  };
}
export function some(f) {
  return (xs) => {
    return (ys) => {
      Data_Array_anyImpl;
      Data_Array_zipWithImpl;
      const $combine = f;
      const $left = xs;
      const $right = ys;
      const $length = $left.length < $right.length ? $left.length : $right.length;
      let $result = false;
      for (let $index = 0; $index < $length; $index++) {
        if ($combine($left[$index])($right[$index])) {
          $result = true;
        }
      }
      return $result;
    };
  };
}
export function custom(p) {
  return (f) => {
    return (xs) => {
      return (ys) => {
        return Data_Array_allImpl(p, Data_Array_zipWithImpl(f, xs, ys));
      };
    };
  };
}
