import * as Data_Functor from "../Data.Functor/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Uncurried from "../Effect.Uncurried/index.js";
export function addToReference(reference, amount) {
  const section56 = reference.value;
  const $value = section56 + amount | 0;
  return reference.value = $value;
}
export function addTwice(reference) {
  const $action = add(reference)(2 | 0);
  return () => {
    const $int = $action();
    return add(reference)(3 | 0)();
  };
}
export function increment(amount) {
  return (reference) => {
    return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(add(reference)(amount(1 | 0)));
  };
}
export function addFive($function) {
  return (reference) => {
    return () => {
      return $function(reference, 5 | 0);
    };
  };
}
export function logTwice(log) {
  return (message) => {
    return () => {
      const $unit = log(message);
      const $argument = message + "!";
      return log($argument);
    };
  };
}
export const add = Effect_Uncurried.runEffectFn2(addToReference);
