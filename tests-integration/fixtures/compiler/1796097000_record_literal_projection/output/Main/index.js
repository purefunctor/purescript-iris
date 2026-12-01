import * as Data_Show from "../Data.Show/index.js";
import * as $runtime from "../runtime.js";
export function simple(x) {
  return x;
}
export function nested(x) {
  return x;
}
export function projectedCall(x) {
  return /* @__PURE__ */ Data_Show.show(Data_Show.showInt)(x);
}
export function discardedOperators(x) {
  return (y) => {
    return x;
  };
}
