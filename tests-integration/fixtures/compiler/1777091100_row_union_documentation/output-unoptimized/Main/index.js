export const Proxy = "Proxy";
export function closedLeftOpenRight(unionRowRowUDict) {
  return "Proxy";
}
export function closedLeftKnownFields(unionRowRowUDict) {
  return "Proxy";
}
export function closedLeftEmpty(unionRowRowUDict) {
  return "Proxy";
}
export function closedRightOutputOpenLeft(unionLRowRowDict) {
  return "Proxy";
}
export function closedRightOutputKnownLeft(unionRowRowRowDict) {
  return "Proxy";
}
export function closedRightOutputDuplicate(unionLRowRowDict) {
  return "Proxy";
}
export function openLeftPrefixOne(unionRowRowUDict) {
  return "Proxy";
}
export function openLeftPrefixMany(unionRowRowUDict) {
  return "Proxy";
}
export function forceSolve(unionRestRowDict) {
  return (unionRestRowDict$1) => {
    return {
      closedLeftOpenRight: closedLeftOpenRight({}),
      closedLeftKnownFields: closedLeftKnownFields({}),
      closedLeftEmpty: closedLeftEmpty({}),
      closedRightOutputOpenLeft: closedRightOutputOpenLeft({}),
      closedRightOutputKnownLeft: closedRightOutputKnownLeft({}),
      closedRightOutputDuplicate: closedRightOutputDuplicate({}),
      openLeftPrefixOne: openLeftPrefixOne({}),
      openLeftPrefixMany: openLeftPrefixMany({})
    };
  };
}
