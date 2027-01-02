import * as $foreign from "./foreign.js";
export function buildIt(dictionary) {
  return dictionary.buildIt;
}
export function test(buildRecordRSDict) {
  return buildIt(buildRecordImpl);
}
export const unsafeSet = $foreign["unsafeSet"];
export const buildRecordImpl = (() => {
  const result = unsafeSet("x")(42 | 0)({});
  const $result = result;
  return { buildIt: $result };
})();
