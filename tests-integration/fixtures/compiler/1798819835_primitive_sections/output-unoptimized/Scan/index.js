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
        return $continue(test(i)(limit))(($unit) => go(limit)(i + (1 | 0) | 0))(f(i));
      };
    };
    return go;
  };
}
export { $continue as "continue" };
