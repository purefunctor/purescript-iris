import * as Data_Show from "../Data.Show/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export function open(showADict) {
  return (value) => {
    const showBDict = Data_Show.showArray(showADict);
    const $result = (b) => (c) => Data_Show.show(showBDict)(b) + (Data_Show.show(Data_Show.showBoolean)(c) + Data_Show.show(showBDict)(b));
    return $result([value])(true);
  };
}
export const closed = (() => {
  const showBDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showBoolean);
  const $result = (a) => (b) => Data_Show_showIntImpl(a) + Data_Show.show(showBDict)(b);
  return $result(1 | 0)([true]);
})();
