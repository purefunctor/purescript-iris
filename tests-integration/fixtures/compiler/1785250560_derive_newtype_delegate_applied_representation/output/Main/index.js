import { showArrayImpl as Data_Show_showArrayImpl } from "../Data.Show/foreign.js";
export function showNonEmpty(showADict) {
  return { show: Data_Show_showArrayImpl(showADict.show) };
}
