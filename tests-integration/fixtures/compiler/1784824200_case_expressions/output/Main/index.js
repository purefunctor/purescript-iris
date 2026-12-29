import * as $runtime from "../runtime.js";
export const Empty = "Empty";
export const One = ($value0) => ({
  tag: "One",
  _1: $value0
});
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function checked(choice) {
  if (choice === "Empty") {
    return 0 | 0;
  }
  if (choice.tag === "One") {
    return choice._1;
  }
  if (choice.tag === "Pair") {
    return choice._1;
  }
  throw $runtime.patternFailure();
}
export function inferred(choice) {
  if (choice === "Empty") {
    return 0 | 0;
  }
  if (choice.tag === "One") {
    return choice._1;
  }
  if (choice.tag === "Pair") {
    return choice._1;
  }
  throw $runtime.patternFailure();
}
export function multiple(first) {
  return (second) => {
    if (first.tag === "One" && second.tag === "One") {
      return first._1;
    }
    if (first.tag === "Pair") {
      return first._1;
    }
    if (second.tag === "One") {
      return second._1;
    }
    return 0 | 0;
  };
}
export function partial(partialDict) {
  return (choice) => {
    if (choice.tag === "One") {
      return choice._1;
    }
    throw $runtime.patternFailure();
  };
}
