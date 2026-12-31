import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Library from "../Library/index.js";
function $build1(arg, arg$1, arg$2) {
  return Data_Show.showRecordFieldsCons({ reflectSymbol: ($argument) => arg })(arg$1)(arg$2);
}
function $build2(arg, arg$1, arg$2) {
  return Data_Eq.eqRowCons(arg)({})({ reflectSymbol: ($argument) => arg$1 })(arg$2);
}
function $build3(arg, arg$1, arg$2) {
  return Data_Ord.ordRecordCons(arg)({})({ reflectSymbol: ($argument) => arg$1 })(arg$2);
}
const $specialized_Data_Show_showRecord_0 = /* @__PURE__ */ Data_Show.showRecord({})({})(/* @__PURE__ */ $build1("fri", /* @__PURE__ */ $build1("mon", /* @__PURE__ */ $build1("sat", /* @__PURE__ */ $build1("sun", /* @__PURE__ */ $build1("thu", /* @__PURE__ */ $build1("tue", /* @__PURE__ */ Data_Show.showRecordFieldsConsNil({ reflectSymbol: ($proxy) => "wed" })(Data_Show.showInt), Data_Show.showInt), Data_Show.showInt), Data_Show.showInt), Data_Show.showInt), Data_Show.showInt), Data_Show.showInt));
export const describe = /* @__PURE__ */ Data_Show.show($specialized_Data_Show_showRecord_0);
export const same = /* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ Data_Eq.eqRec({})(/* @__PURE__ */ $build2(/* @__PURE__ */ $build2(/* @__PURE__ */ $build2(/* @__PURE__ */ $build2(/* @__PURE__ */ $build2(/* @__PURE__ */ $build2(/* @__PURE__ */ $build2(Data_Eq.eqRowNil, "wed", Data_Eq.eqInt), "tue", Data_Eq.eqInt), "thu", Data_Eq.eqInt), "sun", Data_Eq.eqInt), "sat", Data_Eq.eqInt), "mon", Data_Eq.eqInt), "fri", Data_Eq.eqInt)));
export const order = /* @__PURE__ */ Data_Ord.compare(/* @__PURE__ */ Data_Ord.ordRecord({})(/* @__PURE__ */ $build3(/* @__PURE__ */ $build3(/* @__PURE__ */ $build3(/* @__PURE__ */ $build3(/* @__PURE__ */ $build3(/* @__PURE__ */ $build3(/* @__PURE__ */ $build3(Data_Ord.ordRecordNil, "wed", Data_Ord.ordInt), "tue", Data_Ord.ordInt), "thu", Data_Ord.ordInt), "sun", Data_Ord.ordInt), "sat", Data_Ord.ordInt), "mon", Data_Ord.ordInt), "fri", Data_Ord.ordInt)));
export const shared = { describe: /* @__PURE__ */ Data_Show.show($specialized_Data_Show_showRecord_0) };
export const strict = Data_Show.show(Library.showTagged(Library.formatInt));
