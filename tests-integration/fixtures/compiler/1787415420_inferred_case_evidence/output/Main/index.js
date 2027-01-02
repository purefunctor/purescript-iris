import * as $runtime from "../runtime.js";
export function empty(dictionary) {
  return dictionary.empty;
}
export function chooseEmpty(emptyCollectionDict) {
  return (section33) => {
    if (section33 === true) {
      return emptyCollectionDict.empty;
    }
    if (section33 === false) {
      return emptyCollectionDict.empty;
    }
    throw $runtime.patternFailure();
  };
}
