import * as Library from "../Library/index.js";
import * as $foreign from "./foreign.js";
export function forwarded(partialDict) {
  return (first) => {
    return (second) => {
      const extract = (wrapped) => {
        return Library.unwrap(partialDict)(wrapped);
      };
      return {
        first: extract(first),
        second: Library.unwrap(partialDict)(second)
      };
    };
  };
}
export function signed(partialDict) {
  return forwarded(partialDict);
}
export const unsafePartial = $foreign["unsafePartial"];
export const discharged = unsafePartial((partialDict) => forwarded(partialDict));
