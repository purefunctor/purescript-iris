export function singleton(dictionary) {
  return dictionary.singleton;
}
export function produce(dictionary) {
  return dictionary.produce;
}
export function identity(x) {
  return x;
}
export function test(buildFDict) {
  return (section62) => (section63) => section62 ? singleton(buildFDict)(true) : section63 ? produce(buildFDict)(identity)(true) : produce(buildFDict)(identity)(false);
}
