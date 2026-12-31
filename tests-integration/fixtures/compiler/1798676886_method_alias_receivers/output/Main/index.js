import * as Methods from "../Methods/index.js";
export function direct(x) {
  const inspect = Methods.inspect;
  return inspect(x);
}
export function detached(x) {
  const inspect = Methods.inspect;
  return inspect(x);
}
export function increment(x) {
  return Methods.incrementAlias(x);
}
export const local = Methods.inspectAlias;
