import * as Control_Apply from "../Control.Apply/index.js";
import * as Data_Function from "../Data.Function/index.js";
import "../Data.Ring/index.js";
import "../Inherited/index.js";
export function distance(project) {
  return Data_Function.on((left) => (right) => left - right | 0)(project);
}
export function select(f) {
  return (g) => {
    return Control_Apply.apply(Control_Apply.applyFn)(f)(g);
  };
}
export const inherited = 12 | 0;
