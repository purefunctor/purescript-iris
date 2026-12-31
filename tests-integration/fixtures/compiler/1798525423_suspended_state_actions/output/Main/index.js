import * as Library from "../Library/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function read($unit, s, more, done) {
  return more(($unit$1) => done(s, s, Data_Unit.unit));
}
export function advance(f) {
  return ($unit, s, more, done) => more(($unit$1) => done(f(s), s, Data_Unit.unit));
}
export function resumeWith(r) {
  const callback = r.callback;
  return callback(5 | 0, 5 | 0);
}
const suspendStateDictSuspend = /* @__PURE__ */ Library.suspend(Library.suspendState);
