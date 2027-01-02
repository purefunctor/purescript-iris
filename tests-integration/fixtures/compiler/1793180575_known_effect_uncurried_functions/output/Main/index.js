import "../Data.Functor/index.js";
import * as Data_Int_Bits from "../Data.Int.Bits/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Effect_Uncurried from "../Effect.Uncurried/index.js";
export function addToReference(reference, amount) {
  const section61 = reference.value;
  const $value = section61 + amount | 0;
  return reference.value = $value;
}
export function addTwice(reference) {
  return () => {
    addToReference(reference, 2 | 0);
    return addToReference(reference, 3 | 0);
  };
}
export function increment(amount) {
  return (reference) => {
    const $argument = amount(1 | 0);
    return () => {
      addToReference(reference, $argument);
      return Data_Unit.unit;
    };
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
      log(message);
      const $argument = message + "!";
      return log($argument);
    };
  };
}
export function addTo(reference) {
  return Effect_Uncurried.runEffectFn2(addToReference)(reference);
}
export function inverted(reference) {
  return (amount) => {
    const $function = Data_Int_Bits.complement;
    const $argument = amount(3 | 0);
    return () => {
      return $function(addToReference(reference, $argument));
    };
  };
}
export const add = /* @__PURE__ */ Effect_Uncurried.runEffectFn2(addToReference);
