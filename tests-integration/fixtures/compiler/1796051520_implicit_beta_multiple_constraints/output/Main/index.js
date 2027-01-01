import * as Data_Show from "../Data.Show/index.js";
import { showArrayImpl as Data_Show_showArrayImpl, showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export function open(showADict) {
  return (value) => {
    const show = Data_Show_showArrayImpl(Data_Show.show(showADict));
    const $result = (b) => (c) => show(b) + (Data_Show.show(Data_Show.showBoolean)(c) + show(b));
    return $result([value])(true);
  };
}
export const closed = (() => {
  const showBDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showBoolean);
  const $result = (a) => (b) => Data_Show_showIntImpl(a) + Data_Show.show(showBDict)(b);
  return $result(1 | 0)([true]);
})();
