import * as Library from "../Library/index.js";
export function indirect(x) {
  return Library.call(x);
}
export function direct(f) {
  return (x) => {
    return (y) => {
      return Library.forward(f)(Library.observe(x))(Library.observe(y));
    };
  };
}
export function member(r) {
  return (x) => {
    return (y) => {
      return Library.forward(r.op)(Library.observe(x))(Library.observe(y));
    };
  };
}
export function partial(f) {
  return (x) => {
    return Library.forward(f)(Library.observe(x));
  };
}
