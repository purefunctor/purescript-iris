function test_(bindMDict) {
  return (applicativeMDict) => {
    return bindMDict.bind(applicativeMDict.pure(1 | 0))((x) => applicativeMDict.pure(x));
  };
}
export const test = (() => {
  return () => {
    return 1 | 0;
  };
})();
export { test_ as "test'" };
