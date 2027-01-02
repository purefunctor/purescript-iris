import { showArrayImpl as Data_Show_showArrayImpl } from "../Data.Show/foreign.js";
export function open(showADict) {
  return (value) => {
    const show = Data_Show_showArrayImpl(showADict.show);
    const $result = (other) => show(other) + show(other);
    return $result([value]);
  };
}
export function superclass(ordADict) {
  return (left) => (right) => ordADict.Eq0().eq(left)(right);
}
