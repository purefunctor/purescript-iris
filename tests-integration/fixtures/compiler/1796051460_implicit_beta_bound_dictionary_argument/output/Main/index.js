import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Show from "../Data.Show/index.js";
import { showArrayImpl as Data_Show_showArrayImpl } from "../Data.Show/foreign.js";
export function open(showADict) {
  return (value) => {
    const show = Data_Show_showArrayImpl(Data_Show.show(showADict));
    const $result = (other) => show(other) + show(other);
    return $result([value]);
  };
}
export function superclass(ordADict) {
  return (left) => {
    return (right) => {
      const eqBDict = ordADict.Eq0();
      const $result = (x) => (y) => Data_Eq.eq(eqBDict)(x)(y);
      return $result(left)(right);
    };
  };
}
