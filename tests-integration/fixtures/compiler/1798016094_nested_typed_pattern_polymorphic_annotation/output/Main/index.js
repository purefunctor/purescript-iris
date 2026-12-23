export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function constructor($pair) {
  if ($pair.tag === "Pair") {
    const { _1: $function } = $pair;
    return $function("text");
  } else {
    throw new Error("Pattern match failure");
  }
}
export function operator($pair) {
  if ($pair.tag === "Pair") {
    const { _1: $function } = $pair;
    return $function("text");
  } else {
    throw new Error("Pattern match failure");
  }
}
export function record($record) {
  const $function = $record.field;
  return $function("text");
}
export function array($array) {
  if (Array.isArray($array) && $array.length === 1) {
    const $function = $array[0];
    return $function("text");
  }
  return "empty";
}
