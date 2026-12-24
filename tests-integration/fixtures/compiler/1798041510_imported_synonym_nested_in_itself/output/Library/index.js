export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function make(x) {
  return ($int) => {
    return ($b) => {
      return {
        tag: "Box",
        _1: x
      };
    };
  };
}
