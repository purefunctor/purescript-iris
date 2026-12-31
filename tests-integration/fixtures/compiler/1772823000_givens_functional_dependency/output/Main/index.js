export function convert(dictionary) {
  return dictionary.convert;
}
export function useGiven(convertIntXDict) {
  return convert(convertIntXDict)(42 | 0);
}
export function relate(dictionary) {
  return dictionary.relate;
}
export function useRelate(relateIntStringYDict) {
  return relate(relateIntStringYDict)(1 | 0)("hello");
}
