import "../Data.Functor/index.js";
export function capture(f) {
  return (n) => {
    const x = f(f(n));
    const $value = ($argument0) => x;
    return () => {
      return n;
    };
  };
}
