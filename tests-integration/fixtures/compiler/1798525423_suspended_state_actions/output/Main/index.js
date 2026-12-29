import * as $runtime from "../runtime.js";
import * as Library from "../Library/index.js";
export function advance(f) {
  return /* @__PURE__ */ suspendStateDictSuspend((s) => ({
    tag: "Tuple",
    _1: s,
    _2: f(s)
  }));
}
export function resumeWith(r) {
  const $scrutinee = {
    tag: "Tuple",
    _1: r.callback,
    _2: 5 | 0
  };
  if ($scrutinee.tag === "Tuple") {
    const { _1: callback, _2: state } = $scrutinee;
    return callback(state, state);
  }
  throw $runtime.patternFailure();
}
const suspendStateDictSuspend = /* @__PURE__ */ Library.suspend(Library.suspendState);
export const read = /* @__PURE__ */ suspendStateDictSuspend((s) => ({
  tag: "Tuple",
  _1: s,
  _2: s
}));
