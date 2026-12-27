import * as $runtime from "../runtime.js";
export function testGuarded($boolean) {
  if ($boolean === true) {
    if (false) {
      return 1 | 0;
    }
  }
  if ($boolean === false) {
    return 0 | 0;
  }
  $runtime.fail();
}
export function testGuardedBoth($boolean) {
  if ($boolean === true) {
    return 1 | 0;
  }
  if ($boolean === false) {
    return 0 | 0;
  }
  $runtime.fail();
}
