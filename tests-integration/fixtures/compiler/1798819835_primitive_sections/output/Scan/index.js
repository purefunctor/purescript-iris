import * as Data_Unit from "../Data.Unit/index.js";
function $continue(condition) {
  return (next) => {
    return (result) => {
      if (condition) {
        return next(Data_Unit.unit);
      } else {
        return result;
      }
    };
  };
}
export function scan(test) {
  return (f) => {
    const go = (limit) => {
      return (i) => {
        let $argument0 = limit;
        let $argument1 = i;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          const condition = test($currentArgument1)($currentArgument0);
          const result = f($currentArgument1);
          if (condition) {
            $argument0 = $currentArgument0;
            $argument1 = $currentArgument1 + (1 | 0) | 0;
            continue;
          } else {
            return result;
          }
        }
      };
    };
    return go;
  };
}
export { $continue as "continue" };
