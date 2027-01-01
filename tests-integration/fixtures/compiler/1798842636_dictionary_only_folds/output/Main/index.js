import * as Control_Category from "../Control.Category/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
export function collapse(foldableFDict) {
  return (monoidADict) => {
    return Data_Foldable.foldMap(foldableFDict)(monoidADict)(Control_Category.identity(Control_Category.categoryFn));
  };
}
export const optionalText = collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidString);
export const resultText = collapse(Data_Foldable.foldableEither)(Data_Monoid.monoidString);
export const optionalArray = collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidArray);
