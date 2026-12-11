import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
function test_(bindMDict) {
  return (applicativeMDict) => {
    return /* @__PURE__ */ Control_Bind.bind(bindMDict)(/* @__PURE__ */ Control_Applicative.pure(applicativeMDict)(1 | 0))((x) => /* @__PURE__ */ Control_Applicative.pure(applicativeMDict)(x));
  };
}
export const test = /* @__PURE__ */ (() => {
  return () => {
    return 1 | 0;
  };
})();
export { test_ as "test'" };
