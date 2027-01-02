import * as Data_Unit from "../Data.Unit/index.js";
import * as $foreign from "./foreign.js";
export function chained(seed) {
  const $action = constructST("first")(seed);
  return () => {
    const first = $action();
    const secondInput = { first };
    const $action$1 = constructST("second")(secondInput);
    const second = $action$1();
    const result = {
      first,
      second
    };
    return constructST("third")(result)();
  };
}
export function discarded(seed) {
  const $action = constructST("discard-first")(Data_Unit.unit);
  return () => {
    $action();
    const result = mark("discard-let")(seed);
    return constructST("discard-second")(result)();
  };
}
export function pureAfterBind(seed) {
  const $action = constructST("pure-action")(seed);
  return () => {
    const value = $action();
    const result = { value };
    return mark("pure-body")(result);
  };
}
export const constructST = $foreign["constructST"];
export const mark = $foreign["mark"];
