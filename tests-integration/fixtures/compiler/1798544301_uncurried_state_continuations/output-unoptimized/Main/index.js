import * as Data_Function_Uncurried from "../Data.Function.Uncurried/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function state(action) {
  return (done, s) => action(Data_Function_Uncurried.runFn2(done))(s);
}
export function resume(action) {
  return (done) => {
    return (s) => {
      return action(Data_Function_Uncurried.mkFn2(done), s);
    };
  };
}
export function step(first) {
  return (next) => {
    return state((done) => (s) => resume(first)((s1) => (a) => resume(next(a))(done)(s1))(s));
  };
}
export function write(n) {
  return state((done) => ($int) => done(n)(Data_Unit.unit));
}
export const read = /* @__PURE__ */ state((done) => (s) => done(s)(s));
export const advance = /* @__PURE__ */ step(read)((before) => step(write(before + (1 | 0) | 0))(($unit) => step(read)((after) => write(after + (2 | 0) | 0))));
