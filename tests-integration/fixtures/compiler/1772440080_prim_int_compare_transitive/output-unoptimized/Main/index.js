export function assertLesser(compareLRLTDict) {
  return "Proxy";
}
export function assertGreater(compareLRGTDict) {
  return "Proxy";
}
export function assertEqual(compareLREQDict) {
  return "Proxy";
}
export function transLt(compareMNLTDict) {
  return (compareNPLTDict) => {
    return ($proxy) => assertLesser({});
  };
}
export function transLtEq(compareMNLTDict) {
  return (compareNPEQDict) => {
    return ($proxy) => assertLesser({});
  };
}
export function transEqGt(compareMNEQDict) {
  return (compareNPGTDict) => {
    return ($proxy) => assertGreater({});
  };
}
export function transSymmEq(compareNMEQDict) {
  return (compareNPEQDict) => {
    return ($proxy) => assertEqual({});
  };
}
