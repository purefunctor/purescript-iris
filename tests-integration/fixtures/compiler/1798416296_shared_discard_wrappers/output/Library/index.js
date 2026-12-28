import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
export function ignore(functorFDict) {
  return (action) => /* @__PURE__ */ Data_Functor.void(functorFDict)(action);
}
export function step(bindMDict) {
  return (action) => (next) => /* @__PURE__ */ Control_Bind.bind(bindMDict)(action)(next);
}
export function twice(bindMDict) {
  return (action) => (next) => /* @__PURE__ */ Control_Bind.bind(bindMDict)(/* @__PURE__ */ Control_Bind.bind(bindMDict)(action)(next))(next);
}
