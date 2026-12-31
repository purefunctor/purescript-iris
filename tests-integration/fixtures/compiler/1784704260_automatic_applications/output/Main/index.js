import * as $foreign from "./foreign.js";
function $default(dictionary) {
  return dictionary.default;
}
export function useDefault(defaultADict) {
  return $default(defaultADict);
}
export function useInterleaved(firstADict) {
  return (secondBDict) => {
    return interleaved(firstADict)(secondBDict);
  };
}
export const interleaved = $foreign["interleaved"];
export { $default as "default" };
