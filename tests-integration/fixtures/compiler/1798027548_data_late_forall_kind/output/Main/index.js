export const Tagged = ($value0) => ({
  tag: "Tagged",
  _1: $value0
});
export function inferredRead($tagged) {
  if ($tagged.tag === "Tagged") {
    const { _1: value } = $tagged;
    return value;
  } else {
    throw new Error("Pattern match failure");
  }
}
export function checkedRead($tagged) {
  if ($tagged.tag === "Tagged") {
    const { _1: value } = $tagged;
    return value;
  } else {
    throw new Error("Pattern match failure");
  }
}
export const symbol = {
  tag: "Tagged",
  _1: 0 | 0
};
export const constructor = {
  tag: "Tagged",
  _1: 0 | 0
};
export const inferred = {
  tag: "Tagged",
  _1: 0 | 0
};
