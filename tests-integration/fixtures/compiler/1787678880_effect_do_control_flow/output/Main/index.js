import * as $foreign from "./foreign.js";
export function branched(choose) {
  return (seed) => {
    const $action = constructEffect("branch-action")(seed);
    return () => {
      const value = $action();
      if (choose) {
        return constructEffect("branch-then")(value)();
      } else {
        return constructEffect("branch-else")(value)();
      }
    };
  };
}
export function patternLet(seed) {
  const $action = constructEffect("pattern-action")(seed);
  return () => {
    const value = $action();
    return constructEffect("pattern-result")(value)();
  };
}
export const constructEffect = $foreign["constructEffect"];
