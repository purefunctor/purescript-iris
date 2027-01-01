import "../Data.Show/index.js";
import { showArrayImpl as Data_Show_showArrayImpl, showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export const opaque = Data_Show_showArrayImpl(Data_Show_showIntImpl)([1 | 0, 2 | 0]);
