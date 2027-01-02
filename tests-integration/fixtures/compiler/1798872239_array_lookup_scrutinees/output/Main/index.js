import * as Data_Array from "../Data.Array/index.js";
export function pick(xs) {
  return (i) => {
    const $scrutinee = Data_Array.index(xs)(0 | 0);
    const $has = !(i < 0 || i >= xs.length);
    const $item = $has && xs[i];
    const $scrutinee$1 = Data_Array.index(xs)(xs.length - (1 | 0) | 0);
    if ($scrutinee.tag === "Just" && $scrutinee._1 === (1 | 0) && $has && $scrutinee$1.tag === "Just") {
      const { _1: y } = $scrutinee$1;
      if ($item > y) {
        return $item;
      }
    }
    if ($scrutinee.tag === "Just" && $has && $scrutinee$1.tag === "Just") {
      return ($scrutinee._1 + $item | 0) - $scrutinee$1._1 | 0;
    }
    if ($scrutinee.tag === "Just" && !$has && $scrutinee$1.tag === "Just") {
      return $scrutinee._1 - $scrutinee$1._1 | 0;
    }
    if ($scrutinee === "Nothing" && !$has && $scrutinee$1 === "Nothing") {
      return 0 | 0;
    }
    return 42 | 0;
  };
}
