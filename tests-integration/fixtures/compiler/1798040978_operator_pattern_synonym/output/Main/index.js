export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function prefixPattern(pair) {
  if (pair.tag === "Pair") {
    const { _1: path } = pair;
    return path;
  }
  throw new Error("Pattern match failure");
}
export function operatorPattern(pair) {
  if (pair.tag === "Pair") {
    const { _1: path } = pair;
    return path;
  }
  throw new Error("Pattern match failure");
}
export function nestedOperatorPattern(pair) {
  if (pair.tag === "Pair" && pair._2.tag === "Pair") {
    const { _1: path } = pair._2;
    return path;
  }
  throw new Error("Pattern match failure");
}
