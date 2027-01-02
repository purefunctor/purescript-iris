import * as Data_Unit from "../Data.Unit/index.js";
import * as $foreign from "./foreign.js";
export function chained(seed) {
  const $action = constructEffect("first")(seed);
  return () => {
    const first = $action();
    const secondInput = { first };
    const $action$1 = constructEffect("second")(secondInput);
    const second = $action$1();
    const result = {
      first,
      second
    };
    return constructEffect("third")(result)();
  };
}
export function discarded(seed) {
  const $action = constructEffect("discard-first")(Data_Unit.unit);
  return () => {
    $action();
    const result = mark("discard-let")(seed);
    return constructEffect("discard-second")(result)();
  };
}
export function pureAfterBind(seed) {
  const $action = constructEffect("pure-action")(seed);
  return () => {
    const value = $action();
    const result = { value };
    return mark("pure-body")(result);
  };
}
export const constructEffect = $foreign["constructEffect"];
export const mark = $foreign["mark"];
