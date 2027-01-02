import * as Control from "../Control/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Math_Tools from "../Math.Tools/index.js";
import { showArrayImpl as Data_Show_showArrayImpl, showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export function step(x) {
  return /* @__PURE__ */ Math.imul(Math_Tools.increment(x), 2 | 0);
}
export function aliased(x) {
  return /* @__PURE__ */ Math.imul(x, 4 | 0);
}
export function partial(x) {
  return $specialized_Math_Tools_render_1(x);
}
export function other(x) {
  return $specialized_Math_Tools_render_1(/* @__PURE__ */ Math.imul(Math_Tools.increment(x), 2 | 0));
}
export function third(x) {
  return $specialized_Math_Tools_render_1(/* @__PURE__ */ Math.imul(x + (1 | 0) | 0, 2 | 0));
}
export function full(x) {
  return (suffix) => {
    return Data_Show_showIntImpl(x) + suffix;
  };
}
export function rows(xs) {
  return [
    $specialized_Math_Tools_render_2(xs),
    $specialized_Math_Tools_render_2([1 | 0]),
    $specialized_Math_Tools_render_2([2 | 0])
  ];
}
export function shared(f) {
  return (c) => {
    return (d) => {
      const $scrutinee = c ? f(1 | 0) : f(2 | 0);
      const x = $scrutinee;
      const $scrutinee$1 = d ? f(x) : f(x + (1 | 0) | 0);
      const y = $scrutinee$1;
      return f(/* @__PURE__ */ Math.imul(x, y)) + f(x - y | 0) | 0;
    };
  };
}
const showArrayIntDict = { show: /* @__PURE__ */ Data_Show_showArrayImpl(Data_Show_showIntImpl) };
const $specialized_Math_Tools_render_1 = /* @__PURE__ */ Math_Tools.render(Data_Show.showInt);
const $specialized_Math_Tools_render_2 = /* @__PURE__ */ Math_Tools.render(showArrayIntDict);
export const control = Control.step;
