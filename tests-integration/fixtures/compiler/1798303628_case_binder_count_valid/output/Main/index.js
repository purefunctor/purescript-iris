import * as $runtime from "../runtime.js";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function select(pair) {
  return (flag) => {
    if (pair.tag === "Pair" && flag === true) {
      const { _2: text } = pair;
      return text;
    }
    if (flag === false) {
      return "";
    }
    throw $runtime.patternFailure();
  };
}
