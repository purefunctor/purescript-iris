import * as Control_Category from "../Control.Category/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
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
    return [...functorArrayDictMap(collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidString))(left), ...functorArrayDictMap(collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidString))(right)];
  };
}
const functorArrayDictMap = /* @__PURE__ */ Data_Functor.map(Data_Functor.functorArray);
export const optionalText = collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidString);
export const resultText = collapse(Data_Foldable.foldableEither)(Data_Monoid.monoidString);
export const optionalArray = collapse(Data_Foldable.foldableMaybe)(Data_Monoid.monoidArray);
