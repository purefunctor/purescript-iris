export function constrainedIdentity(valueADict) {
  return (value) => value;
}
export function test(valueADict) {
  return ((valueBDict) => constrainedIdentity(valueBDict))(valueADict);
}
