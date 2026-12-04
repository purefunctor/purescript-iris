import * as Data_Show from "../Data.Show/index.js";
export function f(showIntDict) {
  return (services) => {
    return (x) => x;
  };
}
export function reverse(services) {
  return (showADict) => {
    return (x) => x;
  };
}
export const discard = /* @__PURE__ */ (() => {
  const $scrutinee = (dictionary) => /* @__PURE__ */ f(Data_Show.showInt)({ "Main.Logger": dictionary.getService });
  return 17 | 0;
})();
export const unused = /* @__PURE__ */ (() => {
  const h = (dictionary) => {
    return (dictionary$1) => {
      return /* @__PURE__ */ f(dictionary)({ "Main.Logger": dictionary$1.getService });
    };
  };
  return 19 | 0;
})();
export const used = /* @__PURE__ */ f(Data_Show.showInt)({ "Main.Logger": (environment) => environment.logger })(23 | 0);
export const nested = /* @__PURE__ */ (() => {
  let $result;
  const $scrutinee = /* @__PURE__ */ reverse({ "Main.Logger": (environment) => environment.logger });
  $result = 29 | 0;
  const result = $result;
  return result;
})();
