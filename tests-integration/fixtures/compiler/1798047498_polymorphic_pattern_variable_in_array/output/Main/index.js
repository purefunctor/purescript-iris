export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function useIdentities($array) {
  return 0 | 0;
}
export function useMonomorphic($array) {
  return 0 | 0;
}
export function applyFlipped(a) {
  return (f) => {
    return f(a);
  };
}
export function single($box) {
  if ($box.tag === "Box") {
    const { _1: f } = $box;
    return applyFlipped([f])(useIdentities);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function several($box) {
  if ($box.tag === "Box") {
    const { _1: f } = $box;
    return applyFlipped([f, f])(useIdentities);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function recordPun($record) {
  const f = $record.f;
  return applyFlipped([f])(useIdentities);
}
export function checked($box) {
  if ($box.tag === "Box") {
    const { _1: f } = $box;
    return useMonomorphic([f]);
  } else {
    throw new Error("Pattern match failure");
  }
}
