import * as Data_Unit from "../Data.Unit/index.js";
export function sharedEffect(left) {
  return (right) => {
    const total = left + right | 0;
    return () => {
      return total;
    };
  };
}
export function runningBind(left) {
  return (right) => {
    return () => {
      const total = left + right | 0;
      return total;
    };
  };
}
