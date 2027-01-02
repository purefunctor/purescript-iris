import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function record(showADict) {
  return (value) => {
    return () => {
      let log = "";
      const showBDict = Data_Show.showArray(showADict);
      const $result = (entry) => {
        return () => {
          const section68 = log;
          const $value = section68 + Data_Show.show(showBDict)(entry);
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
