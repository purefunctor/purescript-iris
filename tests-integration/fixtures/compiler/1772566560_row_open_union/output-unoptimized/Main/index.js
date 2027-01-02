export const Proxy = "Proxy";
export function openLeft(unionRowRowUDict) {
  return "Proxy";
}
export function openRight(unionRowRowUDict) {
  return "Proxy";
}
export function backwardLeft(unionLRowRowDict) {
  return "Proxy";
}
export function backwardRight(unionRowRRowDict) {
  return "Proxy";
}
export function forceSolve(unionLRowRowDict) {
  return (unionRRowDict) => {
    return {
      openLeft: openLeft({}),
      openRight: openRight({}),
      backwardLeft: backwardLeft(unionLRowRowDict),
      backwardRight: backwardRight({})
    };
  };
}
