export function inlined(x) {
  return {
    value: x,
    label: "unused"
  }.value;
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
