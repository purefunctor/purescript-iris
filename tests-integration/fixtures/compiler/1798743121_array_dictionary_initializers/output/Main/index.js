import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Show from "../Data.Show/index.js";
export const describe = /* @__PURE__ */ Data_Show.show(/* @__PURE__ */ Data_Show.showArray(/* @__PURE__ */ Data_Show.showRecord({})({})(/* @__PURE__ */ Data_Show.showRecordFieldsConsNil({ reflectSymbol: ($proxy) => "items" })(/* @__PURE__ */ Data_Show.showArray(Data_Show.showInt)))));
export const same = /* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ Data_Eq.eqArray(/* @__PURE__ */ Data_Eq.eqRec({})(/* @__PURE__ */ Data_Eq.eqRowCons(Data_Eq.eqRowNil)({})({ reflectSymbol: ($proxy) => "items" })(/* @__PURE__ */ Data_Eq.eqArray(Data_Eq.eqInt)))));
