import * as Library from "../Library/index.js";
import * as $foreign from "./foreign.js";
export function forwarded(partialDict) {
  return (first) => (second) => ({
    first: ((wrapped) => Library.unwrap(partialDict)(wrapped))(first),
    second: Library.unwrap(partialDict)(second)
  });
}
export function signed(partialDict) {
  return forwarded(partialDict);
}
export const unsafePartial = $foreign["unsafePartial"];
export const discharged = unsafePartial((partialDict) => forwarded(partialDict));
