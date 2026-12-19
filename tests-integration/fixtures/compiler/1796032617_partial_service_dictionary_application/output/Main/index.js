import * as Data_Show from "../Data.Show/index.js";
export function f(showIntDict) {
  return (hasLoggerRDict) => {
    return (x) => x;
  };
}
export function reverse(hasLoggerServicesDict) {
  return (showADict) => {
    return (x) => x;
  };
}
export const discard = /* @__PURE__ */ (() => {
  const $scrutinee = /* @__PURE__ */ f(Data_Show.showInt);
  return 17 | 0;
})();
export const unused = /* @__PURE__ */ (() => {
  const h = f;
  return 19 | 0;
})();
export const used = /* @__PURE__ */ (() => {
  const h = /* @__PURE__ */ f(Data_Show.showInt);
  return /* @__PURE__ */ h({ getService: (environment) => environment["Main.Logger"] })(23 | 0);
})();
export const nested = /* @__PURE__ */ (() => {
  let $result;
  const $scrutinee = /* @__PURE__ */ reverse({ getService: (environment) => environment["Main.Logger"] });
  $result = 29 | 0;
  const result = $result;
  return result;
})();
