function $const(a) {
  return ($b) => {
    return a;
  };
}
export function choose($int) {
  return (a) => {
    return ($b) => {
      return a;
    };
  };
}
export const normal = { parenthesised: $const };
export const prenex = {
  variable: choose,
  application: (a) => ($b) => a
};
export { $const as "const" };
