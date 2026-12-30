import * as $foreign from "./foreign.js";
export function checked(x) {
  return inspect(x) + (1 | 0) | 0;
}
export function viaAlias(x) {
  return inspectAlias(x);
}
export function viaPartial(x) {
  return partial(x) + (1 | 0) | 0;
}
export function invoke(f) {
  return (x) => {
    return f(x);
  };
}
export function invoke2(f) {
  return (x) => {
    return (y) => {
      return f(x, y);
    };
  };
}
export function composeWith(f) {
  return (composeArgument) => /* @__PURE__ */ partial(/* @__PURE__ */ f(composeArgument));
}
export function addLimit(x) {
  return x + limit | 0;
}
export const inspect = $foreign["inspect"];
export const difference = $foreign["difference"];
export const offset = $foreign["offset"];
export const limit = $foreign["limit"];
export const inspectAlias = inspect;
export const partial = /* @__PURE__ */ offset(3 | 0);
