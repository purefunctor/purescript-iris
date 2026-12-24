export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const RowBox = ($value0) => ({
  tag: "RowBox",
  _1: $value0
});
export function previous($record) {
  return ($record$1) => {
    const value = $record$1.value;
    return {
      tag: "Box",
      _1: value
    };
  };
}
export function next($record) {
  return ($record$1) => {
    const next$1 = $record$1.next;
    return {
      tag: "Box",
      _1: next$1
    };
  };
}
export function row($record) {
  return (x) => {
    return {
      tag: "RowBox",
      _1: x
    };
  };
}
