import "../Data.Boolean/index.js";
import * as $foreign from "./foreign.js";
export function test(x) {
  const n = x;
  if (lessThan(n)(0 | 0)) {
    return 0 | 0;
  } else {
    return n;
  }
}
function test_(x) {
  const n = x;
  if (lessThan(n)(0 | 0)) {
    return 0 | 0;
  } else {
    return n;
  }
}
export function test2(x) {
  const n = x;
  if (lessThan(n)(0 | 0)) {
    return 0 | 0;
  } else {
    return n;
  }
}
function test2_(x) {
  const n = x;
  if (lessThan(n)(0 | 0)) {
    return 0 | 0;
  } else {
    return n;
  }
}
export const lessThan = $foreign["lessThan"];
export { test_ as "test'" };
export { test2_ as "test2'" };
