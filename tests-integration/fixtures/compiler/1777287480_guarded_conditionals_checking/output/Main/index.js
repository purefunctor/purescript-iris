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
  return (section62) => (section63) => section62 ? buildFDict.singleton(true) : section63 ? buildFDict.produce(identity)(true) : buildFDict.produce(identity)(false);
}
