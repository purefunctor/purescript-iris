import * as $runtime from "../runtime.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Stream from "../Stream/index.js";
export function before(n) {
  return plain(n + (1 | 0) | 0);
}
export function plain(limit) {
  return Stream.count({
    tag: "Stream",
    _1: (i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(i + (1 | 0) | 0)
  });
}
export function after(n) {
  return plain(n + (1 | 0) | 0);
}
export function destructured(limit) {
  const $scrutinee = {
    tag: "Tuple",
    _1: Stream.count({
      tag: "Stream",
      _1: (i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(i + (1 | 0) | 0)
    }),
    _2: 2 | 0
  };
  if ($scrutinee.tag === "Tuple") {
    return $scrutinee._1 - $scrutinee._2 | 0;
  } else {
    throw $runtime.patternFailure();
  }
}
