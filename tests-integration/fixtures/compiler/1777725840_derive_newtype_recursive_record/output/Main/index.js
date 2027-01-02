export const Nothing = "Nothing";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export function eqMaybe(eqADict) {
  return { eq: ($maybe) => ($maybe$1) => true };
}
export function eqListType(eqADict) {
  const eqFocusDict = eqMaybe(eqListType(eqADict));
  return { eq: (ra) => {
    return (rb) => {
      const arg = ra.tail;
      const arg$1 = rb.tail;
      return ra.head === rb.head;
    };
  } };
}
