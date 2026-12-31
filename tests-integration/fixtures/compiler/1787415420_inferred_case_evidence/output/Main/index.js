import * as $runtime from "../runtime.js";
export function empty(dictionary) {
  return dictionary.empty;
}
export function chooseEmpty(emptyCollectionDict) {
  return (section33) => {
    if (section33 === true) {
      return empty(emptyCollectionDict);
    }
    if (section33 === false) {
      return empty(emptyCollectionDict);
    }
    throw $runtime.patternFailure();
  };
}
