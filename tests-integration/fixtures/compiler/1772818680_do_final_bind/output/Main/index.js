import * as Control_Applicative from "../Control.Applicative/index.js";
function test_(applicativeFDict) {
  return Control_Applicative.pure(applicativeFDict)(1 | 0);
}
export const test = (() => {
  return () => {
    return 1 | 0;
  };
})();
export { test_ as "test'" };
