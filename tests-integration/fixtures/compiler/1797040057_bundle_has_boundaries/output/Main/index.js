export function rows(hasARDict) {
  return (hasBSDict) => {
    return ($record) => ($record$1) => 0 | 0;
  };
}
export function between(hasARDict) {
  return (otherADict) => {
    return (hasBRDict) => {
      return ($record) => 0 | 0;
    };
  };
}
export function scoped(hasARDict) {
  return (hasBRDict) => {
    return ($record) => (x) => x;
  };
}
