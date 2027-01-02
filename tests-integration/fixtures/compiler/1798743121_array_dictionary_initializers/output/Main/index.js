import "../Data.Eq/index.js";
import "../Data.Show/index.js";
import { eqArrayImpl as Data_Eq_eqArrayImpl } from "../Data.Eq/foreign.js";
import { showArrayImpl as Data_Show_showArrayImpl, showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export const describe = /* @__PURE__ */ (() => {
  const show = /* @__PURE__ */ Data_Show_showArrayImpl(Data_Show_showIntImpl);
  return /* @__PURE__ */ Data_Show_showArrayImpl((record) => "{" + (" " + ("items" + (": " + (show(record.items) + " }")))));
})();
export const same = /* @__PURE__ */ (() => {
  const eq = /* @__PURE__ */ Data_Eq_eqArrayImpl((left) => (right) => left === right);
  return /* @__PURE__ */ Data_Eq_eqArrayImpl((ra) => (rb) => eq(ra.items)(rb.items));
})();
