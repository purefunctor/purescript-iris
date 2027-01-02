export function compareWith(eqADict) {
  return (left) => (right) => eqADict.eq(left)(right);
}
