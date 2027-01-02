import * as Data_Unit from "../Data.Unit/index.js";
export function ignore(functorFDict) {
  return (action) => functorFDict.map(($b) => Data_Unit.unit)(action);
}
export function step(bindMDict) {
  return (action) => (next) => bindMDict.bind(action)(next);
}
export function twice(bindMDict) {
  return (action) => (next) => bindMDict.bind(bindMDict.bind(action)(next))(next);
}
