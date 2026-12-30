import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
export function addToReference(reference, amount) {
  const section59 = reference.value;
  const $value = section59 + amount | 0;
  return reference.value = $value;
}
export function addTwice(value) {
  return Control_Monad_ST_Internal.run(() => {
    const reference = { value };
    addToReference(reference, 2 | 0);
    return addToReference(reference, 3 | 0);
  });
}
