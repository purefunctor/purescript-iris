export function show(dictionary) {
  return dictionary.show;
}
export function interleaved(dictionary) {
  return dictionary.interleaved;
}
export const record = { show: (eqADict) => show(eqADict) };
export const interleavedRecord = { interleaved: (firstADict) => (secondBDict) => interleaved(firstADict)(secondBDict) };
