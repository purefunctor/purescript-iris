import "../Data.Boolean/index.js";
import * as $foreign from "./foreign.js";
export function test(x) {
  if (lessThan(x)(0 | 0)) {
    return 0 | 0;
  } else {
    return x;
  }
}
function test_(x) {
  if (lessThan(x)(0 | 0)) {
    return 0 | 0;
  } else {
    return x;
  }
}
export function test2(x) {
  if (lessThan(x)(0 | 0)) {
    return 0 | 0;
  } else {
    return x;
  }
}
function test2_(x) {
  if (lessThan(x)(0 | 0)) {
    return 0 | 0;
  } else {
    return x;
  }
}
export const lessThan = $foreign["lessThan"];
export { test_ as "test'" };
export { test2_ as "test2'" };
