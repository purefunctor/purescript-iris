import "../Data.Show/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export function simple(x) {
  return x;
}
export function nested(x) {
  return x;
}
export function projectedCall(x) {
  return /* @__PURE__ */ Data_Show_showIntImpl(x);
}
export function discardedOperators(x) {
  return (y) => {
    return x;
  };
}
