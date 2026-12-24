export const Effect = ($value0) => ({
  tag: "Effect",
  _1: $value0
});
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function offset(dictionary) {
  return dictionary.offset;
}
export function useIdentity($box) {
  if ($box.tag === "Box") {
    const { _1: $function } = $box;
    return $function(5 | 0);
  } else {
    throw new Error("Pattern match failure");
  }
}
export function run($effect) {
  if ($effect.tag === "Effect") {
    const { _1: value } = $effect;
    return value;
  } else {
    throw new Error("Pattern match failure");
  }
}
export function map($function) {
  return (effect) => {
    const $scrutinee = /* @__PURE__ */ effect(offset1);
    if ($scrutinee.tag === "Effect") {
      const { _1: value } = $scrutinee;
      return {
        tag: "Effect",
        _1: $function(value)
      };
    }
    throw new Error("Pattern match failure");
  };
}
export const offset1 = { offset: 10 | 0 };
export const newBox = {
  tag: "Effect",
  _1: {
    tag: "Box",
    _1: (value) => value
  }
};
export const result = run(map((box) => useIdentity(box))((offsetDict) => true ? newBox : newBox));
