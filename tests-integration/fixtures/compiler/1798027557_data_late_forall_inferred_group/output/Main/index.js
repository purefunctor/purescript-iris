export const Rose = ($value0) => ($value1) => ({
  tag: "Rose",
  _1: $value0,
  _2: $value1
});
export const Forest = ($value0) => ({
  tag: "Forest",
  _1: $value0
});
export function forest($rose) {
  if ($rose.tag === "Rose" && $rose._2.tag === "Forest") {
    const { _1: trees } = $rose._2;
    return trees;
  } else {
    throw new Error("Pattern match failure");
  }
}
export const rose = {
  tag: "Rose",
  _1: 0 | 0,
  _2: {
    tag: "Forest",
    _1: [{
      tag: "Rose",
      _1: 1 | 0,
      _2: {
        tag: "Forest",
        _1: []
      }
    }]
  }
};
