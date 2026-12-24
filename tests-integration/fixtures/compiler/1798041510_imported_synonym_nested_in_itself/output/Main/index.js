import * as Library from "../Library/index.js";
export function value($int) {
  return (x) => {
    return {
      tag: "Box",
      _1: x
    };
  };
}
export function applied(x) {
  return Library.make(x)(0 | 0)("text");
}
