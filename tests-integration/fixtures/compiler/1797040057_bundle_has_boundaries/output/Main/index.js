export function rows(hasARDict) {
  return (hasBSDict) => {
    return ($environment) => ($environment$1) => 0 | 0;
  };
}
export function between(hasARDict) {
  return (otherADict) => {
    return (hasBRDict) => {
      return ($environment) => 0 | 0;
    };
  };
}
export function scoped(hasARDict) {
  return (hasBRDict) => {
    return ($environment) => (x) => x;
  };
}
