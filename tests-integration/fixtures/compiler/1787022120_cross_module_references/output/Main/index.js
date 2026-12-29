import * as $runtime from "../runtime.js";
import * as Library from "../Library/index.js";
export function unbox($box) {
  if ($box.tag === "Box") {
    return $box._1;
  } else {
    throw $runtime.patternFailure();
  }
}
export const fromLibrary = unbox(Library.box);
export const directReference = Library.libraryValue;
