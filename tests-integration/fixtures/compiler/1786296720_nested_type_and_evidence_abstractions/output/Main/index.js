export function show(dictionary) {
  return dictionary.show;
}
export function interleaved(dictionary) {
  return dictionary.interleaved;
}
export const record = { show: (eqADict) => eqADict.show };
export const interleavedRecord = { interleaved: (firstADict) => (secondBDict) => firstADict.interleaved(secondBDict) };
