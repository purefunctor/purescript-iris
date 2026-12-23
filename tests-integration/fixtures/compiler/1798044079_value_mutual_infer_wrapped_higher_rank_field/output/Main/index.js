export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function make(n) {
  const ignored = call(n);
  return boxed;
}
export function call(n) {
  const $scrutinee = make(n);
  if ($scrutinee.tag === "Box") {
    const { _1: record } = $scrutinee;
    return record.run(1 | 0);
  }
  throw new Error("Pattern match failure");
}
export const identities = { run: (value) => value };
export const boxed = {
  tag: "Box",
  _1: identities
};
