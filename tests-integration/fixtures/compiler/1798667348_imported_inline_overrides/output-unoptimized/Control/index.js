import * as Math_Tools from "../Math.Tools/index.js";
export function step(x) {
  return Math_Tools.double(Math_Tools.increment(x));
}
export const twice = Math_Tools.double;
export const again = twice;
