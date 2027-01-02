export function convert(dictionary) {
  return dictionary.convert;
}
export function useGiven(convertIntXDict) {
  return convertIntXDict.convert(42 | 0);
}
export function relate(dictionary) {
  return dictionary.relate;
}
export function useRelate(relateIntStringYDict) {
  return relateIntStringYDict.relate(1 | 0)("hello");
}
