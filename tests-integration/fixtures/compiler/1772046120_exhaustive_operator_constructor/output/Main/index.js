import * as $runtime from "../runtime.js";
export const Cons = ($value0) => ($value1) => ({
  tag: "Cons",
  _1: $value0,
  _2: $value1
});
export const Nil = "Nil";
export function head($list) {
  if ($list.tag === "Cons") {
    return $list._1;
  } else {
    throw $runtime.patternFailure();
  }
}
