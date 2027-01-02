import * as $runtime from "../runtime.js";
export const Identity = ($value0) => ({
  tag: "Identity",
  _1: $value0
});
export function letBinding(value) {
  const local = value;
  return local;
}
export function whereBinding(value) {
  const local = value;
  return local;
}
export function siblingPolymorphicBindings(value) {
  const first = (inner) => {
    return inner;
  };
  const second = (inner$1) => {
    return inner$1;
  };
  return {
    first: first(value),
    second: second(value)
  };
}
export function unIdentity(value) {
  if (value.tag === "Identity") {
    return value._1;
  } else {
    throw $runtime.patternFailure();
  }
}
