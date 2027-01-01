import * as $runtime from "../runtime.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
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
export const optionalArray = collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidArray);
