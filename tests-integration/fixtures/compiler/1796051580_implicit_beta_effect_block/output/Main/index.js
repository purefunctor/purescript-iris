import * as Data_Unit from "../Data.Unit/index.js";
import { showArrayImpl as Data_Show_showArrayImpl } from "../Data.Show/foreign.js";
export function record(showADict) {
  return (value) => {
    return () => {
      let log = "";
      const showBDict = { show: Data_Show_showArrayImpl(showADict.show) };
      const $result = (entry) => {
        return () => {
          const section68 = log;
          const $value = section68 + showBDict.show(entry);
          log = $value;
          return Data_Unit.unit;
        };
      };
      const $action = $result([value]);
      $action();
      const section94 = log;
      const $value$1 = section94 + "1";
      log = $value$1;
      return log;
    };
  };
}
