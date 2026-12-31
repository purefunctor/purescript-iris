import * as Control_Apply from "../Control.Apply/index.js";
import * as Data_Function from "../Data.Function/index.js";
import * as Data_Ring from "../Data.Ring/index.js";
import "../Inherited/index.js";
export function distance(project) {
  return Data_Function.on(/* @__PURE__ */ Data_Ring.sub(Data_Ring.ringInt))(project);
}
export function select(f) {
  return (g) => {
    return /* @__PURE__ */ Control_Apply.apply(Control_Apply.applyFn)(f)(g);
  };
}
export const inherited = 12 | 0;
