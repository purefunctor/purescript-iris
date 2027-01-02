export function inlined(x) {
  const record = {
    value: x,
    label: "unused"
  };
  return record.value;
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
  const record = {
    inner: {
      value: x,
      other: 1 | 0
    },
    flag: true
  };
  return record.inner.value;
}
