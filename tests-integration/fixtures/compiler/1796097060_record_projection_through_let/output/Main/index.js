export function inlined(x) {
  return x;
}
export function shared(x) {
  const record = {
    value: x,
    label: "unused"
  };
  return record.value + record.value | 0;
}
export function captured(x) {
  const record = {
    value: x,
    label: "unused"
  };
  return ($unit) => record.value;
}
export function nested(x) {
  return {
    value: x,
    other: 1 | 0
  }.value;
}
