import * as Data_Show from "../Data.Show/index.js";
import { showArrayImpl as Data_Show_showArrayImpl, showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export function open(showADict) {
  return (value) => {
    const show = Data_Show_showArrayImpl(/* @__PURE__ */ Data_Show.show(showADict));
    const $result = (b) => (c) => /* @__PURE__ */ show(b) + (/* @__PURE__ */ Data_Show.show(Data_Show.showBoolean)(c) + /* @__PURE__ */ show(b));
    return /* @__PURE__ */ $result([value])(true);
  };
}
export const closed = /* @__PURE__ */ (() => {
  const showBDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showBoolean);
  const $result = (a) => (b) => /* @__PURE__ */ Data_Show_showIntImpl(a) + /* @__PURE__ */ Data_Show.show(showBDict)(b);
  return /* @__PURE__ */ $result(1 | 0)([true]);
})();
