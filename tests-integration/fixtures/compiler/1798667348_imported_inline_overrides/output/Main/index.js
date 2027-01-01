import * as Control from "../Control/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Math_Tools from "../Math.Tools/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export function step(x) {
  return Math_Tools.increment(x) * (2 | 0) | 0;
}
export function aliased(x) {
  return (x * (2 | 0) | 0) * (2 | 0) | 0;
}
export function partial(x) {
  return $specialized_Math_Tools_render_0(x);
}
export function other(x) {
  return $specialized_Math_Tools_render_0(Math_Tools.increment(x) * (2 | 0) | 0);
}
export function third(x) {
  return $specialized_Math_Tools_render_0((x + (1 | 0) | 0) * (2 | 0) | 0);
}
export function full(x) {
  return (suffix) => {
    return Data_Show_showIntImpl(x) + suffix;
  };
}
export function shared(f) {
  return (c) => {
    return (d) => {
      const $scrutinee = c ? f(1 | 0) : f(2 | 0);
      const x = $scrutinee;
      const $scrutinee$1 = d ? f(x) : f(x + (1 | 0) | 0);
      const y = $scrutinee$1;
      return f(x * y | 0) + f(x - y | 0) | 0;
    };
  };
}
const $specialized_Math_Tools_render_0 = /* @__PURE__ */ Math_Tools.render(Data_Show.showInt);
export const control = Control.step;
