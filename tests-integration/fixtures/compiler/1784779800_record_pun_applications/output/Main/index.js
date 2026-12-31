import * as $foreign from "./foreign.js";
export function inferredPun(firstADict) {
  return (secondBDict) => {
    return { interleaved: interleaved(firstADict)(secondBDict) };
  };
}
export function inferredExplicit(firstADict) {
  return (secondBDict) => {
    return { interleaved: interleaved(firstADict)(secondBDict) };
  };
}
export const interleaved = $foreign["interleaved"];
export const fetch = $foreign["fetch"];
export const aliased = 1 | 0;
export const inferredAliasPun = { aliased };
export const inferredAliasExplicit = { aliased };
export const expectedPun = { fetch: (capabilityMDict) => fetch(capabilityMDict) };
export const expectedExplicit = { fetch: (capabilityMDict) => fetch(capabilityMDict) };
