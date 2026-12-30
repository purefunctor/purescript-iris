import * as Math_Tools from "../Math.Tools/index.js";
export function step(x) {
  return Math_Tools.double(x + (1 | 0) | 0);
}
export const twice = Math_Tools.double;
export const again = twice;
