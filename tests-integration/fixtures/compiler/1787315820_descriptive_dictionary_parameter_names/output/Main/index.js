export const Wrapper = ($value0) => ({
  tag: "Wrapper",
  _1: $value0
});
export function equal(dictionary) {
  return dictionary.equal;
}
export function convert(dictionary) {
  return dictionary.convert;
}
export function available(dictionary) {
  return dictionary.available;
}
export function genericEqual(equalValueDict) {
  return (left) => (right) => equalValueDict.equal(left)(right);
}
export function arrayEqual(equalArrayValueDict) {
  return (left) => (right) => equalArrayValueDict.equal(left)(right);
}
export function wrapperEqual(equalWrapperValueDict) {
  return (left) => (right) => equalWrapperValueDict.equal(left)(right);
}
export function concreteEqual(equalIntDict) {
  return (left) => (right) => equalIntDict.equal(left)(right);
}
export function convertToInt(convertValueIntDict) {
  return (value) => convertValueIntDict.convert(value);
}
export function distinctEqual(equalLeftDict) {
  return (equalRightDict) => {
    return (left1) => (left2) => (right1) => (right2) => ({
      left: equalLeftDict.equal(left1)(left2),
      right: equalRightDict.equal(right1)(right2)
    });
  };
}
export function duplicateEqual(equalValueDict) {
  return (equalValueDict$1) => {
    return (left) => (right) => equalValueDict$1.equal(left)(right);
  };
}
export function parameterCollision(equalValueDict) {
  return (equalValueDict$1) => (left) => (right) => equalValueDict$1 ? equalValueDict.equal(left)(right) : false;
}
export function isAvailable(availableDict) {
  return availableDict.available;
}
