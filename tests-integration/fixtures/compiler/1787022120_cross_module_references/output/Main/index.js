import * as $runtime from "../runtime.js";
import * as Library from "../Library/index.js";
export function unbox($box) {
  if ($box.tag === "Box") {
    const { _1: value } = $box;
    return value;
  } else {
    throw $runtime.patternFailure();
  }
}
export const fromLibrary = unbox(Library.box);
export const directReference = Library.libraryValue;
