function test_(applicativeFDict) {
  return applicativeFDict.pure(1 | 0);
}
export const test = (() => {
  return () => {
    return 1 | 0;
  };
})();
export { test_ as "test'" };
