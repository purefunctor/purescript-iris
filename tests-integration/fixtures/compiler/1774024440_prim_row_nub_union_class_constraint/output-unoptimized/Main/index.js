import * as $foreign from "./foreign.js";
export function merge(unionR1R2R3Dict) {
  return (nubR3R4Dict) => {
    return ($record) => ($record$1) => unsafeCoerce({});
  };
}
export function collect(dictionary) {
  return dictionary.collect;
}
export function combine(collectItemsDict) {
  return (unionRowPartialRowDict) => {
    return (nubRowDedupedDict) => {
      return (unionDedupedDeduped_RequiredDict) => {
        return (provided) => {
          return ($items) => {
            const merged = merge(unionRowPartialRowDict)(nubRowDedupedDict)({ key: "value" })(provided);
            return consume(unionDedupedDeduped_RequiredDict)(merged);
          };
        };
      };
    };
  };
}
function combine_(collectItemsDict) {
  return combine(collectItemsDict)({})({})({})({});
}
export const unsafeCoerce = $foreign["unsafeCoerce"];
export const consume = $foreign["consume"];
export const collectArrayString = { collect: (xs) => xs };
export const repro = combine(collectArrayString)({})({})({})({})([]);
export { combine_ as "combine'" };
