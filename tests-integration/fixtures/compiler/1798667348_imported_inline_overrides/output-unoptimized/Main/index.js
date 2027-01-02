import * as Control from "../Control/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Math_Tools from "../Math.Tools/index.js";
export function step(x) {
  return Math_Tools.double(Math_Tools.increment(x));
}
export function aliased(x) {
  return Control.again(Control.twice(x));
}
export function partial(x) {
  return Math_Tools.render(Data_Show.showInt)(x);
}
export function other(x) {
  return Math_Tools.render(Data_Show.showInt)(step(x));
}
export function third(x) {
  return Math_Tools.render(Data_Show.showInt)(control(x));
}
export function full(x) {
  return (suffix) => {
    return Math_Tools.render(Data_Show.showInt)(x)(suffix);
  };
}
export function rows(xs) {
  return [
    Math_Tools.render(showArrayIntDict)(xs),
    Math_Tools.render(showArrayIntDict)([1 | 0]),
    Math_Tools.render(showArrayIntDict)([2 | 0])
  ];
}
export function shared(f) {
  return (c) => {
    return (d) => {
      return Math_Tools.combine(f)(c)(d);
    };
  };
}
const showArrayIntDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showInt);
export const control = Control.step;
