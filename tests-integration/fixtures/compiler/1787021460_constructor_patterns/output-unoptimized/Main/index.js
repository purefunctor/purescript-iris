import * as $runtime from "../runtime.js";
import * as $foreign from "./foreign.js";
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
export const Outer = ($value0) => ({
  tag: "Outer",
  _1: $value0
});
export function first($choice) {
  if ($choice === "Empty") {
    return "Empty";
  }
  if ($choice.tag === "One") {
    return {
      tag: "One",
      _1: $choice._1
    };
  }
  if ($choice.tag === "Pair") {
    const whole = $choice;
    if (whole.tag === "Pair") {
      return {
        tag: "One",
        _1: $choice._1
      };
    }
    return "Empty";
  }
  throw $runtime.patternFailure();
}
export function pair($choice) {
  if ($choice.tag === "Pair") {
    return {
      tag: "Pair",
      _1: $choice._1,
      _2: $choice._2
    };
  }
  const choice = $choice;
  return choice;
}
export function unwrap(value) {
  return value;
}
export function nested($nested) {
  if ($nested.tag === "Outer" && $nested._1.tag === "One") {
    const { _1: value } = $nested._1;
    return {
      tag: "One",
      _1: value
    };
  }
  return "Empty";
}
export function bind(value) {
  return (continuation) => {
    return continuation(value);
  };
}
export function ordinaryBind(identity) {
  return bind(identity)((value) => value);
}
export function partialBind(partialDict) {
  return (choice) => {
    return bind(choice)(($choice) => {
      if ($choice.tag === "One") {
        return $choice._1;
      } else {
        throw $runtime.patternFailure();
      }
    });
  };
}
export const initialFailure = $foreign["initialFailure"];
