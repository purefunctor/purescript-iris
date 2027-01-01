import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
export function performPure(value) {
  return value + (1 | 0) | 0;
}
export function runPure(value) {
  return /* @__PURE__ */ Math.imul(value, 2 | 0);
}
export function runReference(value) {
  return Control_Monad_ST_Internal.run(() => {
    let bindValue = value;
    return bindValue;
  });
}
