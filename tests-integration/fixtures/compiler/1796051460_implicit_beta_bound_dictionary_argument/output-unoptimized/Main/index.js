import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Show from "../Data.Show/index.js";
export function open(showADict) {
  return (value) => {
    const twice = (showBDict) => {
      return (other) => Data_Show.show(showBDict)(other) + Data_Show.show(showBDict)(other);
    };
    return twice(Data_Show.showArray(showADict))([value]);
  };
}
export function superclass(ordADict) {
  return (left) => {
    return (right) => {
      const same = (eqBDict) => {
        return (x) => (y) => Data_Eq.eq(eqBDict)(x)(y);
      };
      return same(ordADict.Eq0())(left)(right);
    };
  };
}
