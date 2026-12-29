import * as $runtime from "../runtime.js";
import * as Data_Array from "../Data.Array/index.js";
export function firstOrEmpty(values) {
  const $scrutinee = Data_Array.head(values);
  if ($scrutinee === "Nothing") {
    return "";
  }
  if ($scrutinee.tag === "Just") {
    const { _1: x } = $scrutinee;
    return x;
  }
  throw $runtime.patternFailure();
}
