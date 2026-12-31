import * as Methods from "../Methods/index.js";
export function direct(x) {
  return Methods.inspect(x);
}
export function detached(x) {
  const inspect = Methods.inspect;
  return inspect(x);
}
export function increment(x) {
  return x + (1 | 0) | 0;
}
export const local = Methods.inspectAlias;
