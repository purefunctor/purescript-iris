export const Proxy = "Proxy";
export const Several = ($value0) => ($value1) => ($value2) => ($value3) => ({
  tag: "Several",
  _1: $value0,
  _2: $value1,
  _3: $value2,
  _4: $value3
});
export function fields($several) {
  if ($several.tag === "Several") {
    const { _1: c, _2: a, _3: b, _4: d } = $several;
    return {
      a,
      b,
      c,
      d
    };
  } else {
    throw new Error("Pattern match failure");
  }
}
export const several = {
  tag: "Several",
  _1: 0 | 0,
  _2: "Proxy",
  _3: "Proxy",
  _4: "Proxy"
};
