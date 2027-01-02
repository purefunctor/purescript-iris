import * as Control_Apply from "../Control.Apply/index.js";
import * as Data_Function from "../Data.Function/index.js";
import * as Data_Ring from "../Data.Ring/index.js";
import * as Inherited from "../Inherited/index.js";
export function distance(project) {
  return Data_Function.on(Data_Ring.sub(Data_Ring.ringInt))(project);
}
export function select(f) {
  return (g) => {
    return Control_Apply.apply(Control_Apply.applyFn)(f)(g);
  };
}
export const inherited = Inherited.distance((section79) => section79 + (2 | 0) | 0)(11 | 0)(4 | 0) + Inherited.select((x) => (y) => /* @__PURE__ */ Math.imul(x, 2 | 0) - y | 0)((section109) => section109 + (3 | 0) | 0)(8 | 0) | 0;
