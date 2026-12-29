import * as $runtime from "../runtime.js";
export const Identity = ($value0) => ({
  tag: "Identity",
  _1: $value0
});
export function letBinding(value) {
  return value;
}
export function whereBinding(value) {
  return value;
}
export function siblingPolymorphicBindings(value) {
  return {
    first: value,
    second: value
  };
}
export function unIdentity(value) {
  if (value.tag === "Identity") {
    return value._1;
  } else {
    throw $runtime.patternFailure();
  }
}
