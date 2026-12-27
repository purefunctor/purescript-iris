import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export function record(showADict) {
  return (value) => {
    return () => {
      let log = "";
      const showBDict = /* @__PURE__ */ Data_Show.showArray(showADict);
      const $result = (entry) => {
        return () => {
          const section68 = log;
          const $value = section68 + /* @__PURE__ */ Data_Show.show(showBDict)(entry);
          log = $value;
          return Data_Unit.unit;
        };
      };
      const $action = /* @__PURE__ */ $result([value]);
      const $unit = $action();
      let $unit$1;
      const section94 = log;
      const $value$1 = section94 + /* @__PURE__ */ Data_Show_showIntImpl(1 | 0);
      log = $value$1;
      $unit$1 = Data_Unit.unit;
      return log;
    };
  };
}
