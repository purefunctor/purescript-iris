import * as Control_Applicative from "../Control.Applicative/index.js";
function test_(applicativeFDict) {
  return /* @__PURE__ */ Control_Applicative.pure(applicativeFDict)(1 | 0);
}
export const test = /* @__PURE__ */ (() => {
  return () => {
    return 1 | 0;
  };
})();
export { test_ as "test'" };
