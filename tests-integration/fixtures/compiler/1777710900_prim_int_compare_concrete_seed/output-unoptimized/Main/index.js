export function assertGreater(compareLRGTDict) {
  return "Proxy";
}
export function assertLesser(compareLRLTDict) {
  return "Proxy";
}
export function weakenZeroToNegOne(compareHGTDict) {
  return assertGreater({});
}
export function weakenZeroToNegTwo(compareHGTDict) {
  return assertGreater({});
}
export function weakenZeroLT(compareHLTDict) {
  return assertLesser({});
}
export function chainAbstractAndConcrete(compareHKGTDict) {
  return (compareKGTDict) => {
    return assertGreater({});
  };
}
