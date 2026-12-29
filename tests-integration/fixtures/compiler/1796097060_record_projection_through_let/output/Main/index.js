export function inlined(x) {
  return x;
}
export function shared(x) {
  return x + x | 0;
}
export function captured(x) {
  const record = {
    value: x,
    label: "unused"
  };
  return ($unit) => record.value;
}
export function nested(x) {
  return x;
}
