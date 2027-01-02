import * as $runtime from "../runtime.js";
import * as Data_Show from "../Data.Show/index.js";
import { showArrayImpl as Data_Show_showArrayImpl, showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export function open(showADict) {
  return (value) => {
    const show = Data_Show_showArrayImpl(showADict.show);
    const $result = (b) => {
      return (c) => {
        const $left = show(b);
        let $result$1;
        $case: {
          if (c === true) {
            $result$1 = "true";
            break $case;
          }
          if (c === false) {
            $result$1 = "false";
            break $case;
          }
          throw $runtime.patternFailure();
        }
        return $left + ($result$1 + show(b));
      };
    };
    return $result([value])(true);
  };
}
export const closed = (() => {
  const showBDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showBoolean);
  const $result = (a) => (b) => Data_Show_showIntImpl(a) + showBDict.show(b);
  return $result(1 | 0)([true]);
})();
