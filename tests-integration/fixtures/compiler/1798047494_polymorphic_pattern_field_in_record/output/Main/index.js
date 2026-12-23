export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function useField($record) {
  const f = $record.f;
  return f(0 | 0);
}
export function useMonomorphic($record) {
  const f = $record.f;
  return f(0 | 0);
}
export function applyFlipped(a) {
  return (f) => {
    return f(a);
  };
}
export function recordField($box) {
  if ($box.tag === "Box") {
    const { _1: f } = $box;
    return applyFlipped({ f })(useField);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function recordPun($record) {
  const f = $record.f;
  return applyFlipped({ f })(useField);
}
export function instantiatedField($box) {
  if ($box.tag === "Box") {
    const { _1: f } = $box;
    return applyFlipped({ f })(useMonomorphic);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function localRecord($box) {
  if ($box.tag === "Box") {
    const { _1: f } = $box;
    return f(0 | 0);
  } else {
    throw new Error("Pattern match failure");
  }
}
