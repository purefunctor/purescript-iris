import * as $runtime from "../runtime.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import "../Data.Functor/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import { arrayMap as Data_Functor_arrayMap } from "../Data.Functor/foreign.js";
export function collapse(foldableFDict) {
  return (monoidADict) => {
    return Data_Foldable.foldMap(foldableFDict)(monoidADict)(Control_Category.identity(Control_Category.categoryFn));
  };
}
export function optionalText($maybe) {
  if ($maybe === "Nothing") {
    return "";
  }
  if ($maybe.tag === "Just") {
    return $maybe._1;
  }
  throw $runtime.patternFailure();
}
export function resultText($either) {
  if ($either.tag === "Left") {
    return "";
  }
  if ($either.tag === "Right") {
    return $either._1;
  }
  throw $runtime.patternFailure();
}
export function applied(value) {
  return (($maybe) => {
    if ($maybe === "Nothing") {
      return "";
    }
    if ($maybe.tag === "Just") {
      return $maybe._1;
    }
    throw $runtime.patternFailure();
  })(value);
}
export function mapped(left) {
  return (right) => {
    return [...Data_Functor_arrayMap(($maybe) => {
      if ($maybe === "Nothing") {
        return "";
      }
      if ($maybe.tag === "Just") {
        return $maybe._1;
      }
      throw $runtime.patternFailure();
    })(left), ...Data_Functor_arrayMap(($maybe$1) => {
      if ($maybe$1 === "Nothing") {
        return "";
      }
      if ($maybe$1.tag === "Just") {
        return $maybe$1._1;
      }
      throw $runtime.patternFailure();
    })(right)];
  };
}
export const optionalArray = collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidArray);
