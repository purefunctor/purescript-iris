import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Show from "../Data.Show/index.js";
export const describe = Data_Show.show(Data_Show.showArray(Data_Show.showRecord({})({})(Data_Show.showRecordFieldsConsNil({ reflectSymbol: ($proxy) => "items" })(Data_Show.showArray(Data_Show.showInt)))));
export const same = Data_Eq.eq(Data_Eq.eqArray(Data_Eq.eqRec({})(Data_Eq.eqRowCons(Data_Eq.eqRowNil)({})({ reflectSymbol: ($proxy) => "items" })(Data_Eq.eqArray(Data_Eq.eqInt)))));
