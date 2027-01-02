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
export function applied(value) {
  return collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidString)(value);
}
export function mapped(left) {
  return (right) => {
    return [...Data_Functor_arrayMap(collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidString))(left), ...Data_Functor_arrayMap(collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidString))(right)];
  };
}
export const optionalText = collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidString);
export const resultText = collapse(Data_Foldable.foldableEither)(Data_Monoid.monoidString);
export const optionalArray = collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidArray);
