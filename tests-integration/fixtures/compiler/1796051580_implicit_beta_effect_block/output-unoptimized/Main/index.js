import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function record(showADict) {
  return (value) => {
    return () => {
      let log = "";
      const write = (showBDict) => {
        return (entry) => {
          return () => {
            const section68 = log;
            const $value = section68 + Data_Show.show(showBDict)(entry);
            log = $value;
            return Data_Unit.unit;
          };
        };
      };
      const announce = (showIntDict) => {
        return () => {
          const section94 = log;
          const $value$1 = section94 + Data_Show.show(showIntDict)(1 | 0);
          log = $value$1;
          return Data_Unit.unit;
        };
      };
      const $action = write(Data_Show.showArray(showADict))([value]);
      $action();
      const $action$1 = announce(Data_Show.showInt);
      $action$1();
      return log;
    };
  };
}
