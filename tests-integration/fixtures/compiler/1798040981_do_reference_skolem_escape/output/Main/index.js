import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Effect_Console from "../Effect.Console/index.js";
export function validPolymorphic(effect) {
  return () => {
    const $array = effect();
    return 1 | 0;
  };
}
export const newEmpty = /* @__PURE__ */ (() => {
  return () => {
    return { value: "Nothing" };
  };
})();
export const main = /* @__PURE__ */ (() => {
  return () => {
    const reference = newEmpty();
    const $value = {
      tag: "Just",
      _1: 1 | 0
    };
    reference.value = $value;
    const text = reference.value;
    return Effect_Console.log(/* @__PURE__ */ Data_Show.show(/* @__PURE__ */ Data_Maybe.showMaybe(Data_Show.showString))(text))();
  };
})();
export const validMonomorphic = /* @__PURE__ */ (() => {
  return () => {
    const reference = newEmpty();
    const $value = {
      tag: "Just",
      _1: 1 | 0
    };
    reference.value = $value;
    return reference.value;
  };
})();
