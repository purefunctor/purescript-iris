import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function ignore(functorFDict) {
  return (action) => Data_Functor.map(functorFDict)(($b) => Data_Unit.unit)(action);
}
export function step(bindMDict) {
  return (action) => (next) => Control_Bind.bind(bindMDict)(action)(next);
}
export function twice(bindMDict) {
  return (action) => (next) => Control_Bind.bind(bindMDict)(Control_Bind.bind(bindMDict)(action)(next))(next);
}
