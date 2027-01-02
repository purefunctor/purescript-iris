import * as Data_Array from "../Data.Array/index.js";
export function pick(xs) {
  return (i) => {
    const $scrutinee = Data_Array.head(xs);
    const $scrutinee$1 = Data_Array.index(xs)(i);
    const $scrutinee$2 = Data_Array.last(xs);
    if ($scrutinee.tag === "Just" && $scrutinee._1 === (1 | 0) && $scrutinee$1.tag === "Just" && $scrutinee$2.tag === "Just") {
      const { _1: x } = $scrutinee$1;
      const { _1: y } = $scrutinee$2;
      if (x > y) {
        return x;
      }
    }
    if ($scrutinee.tag === "Just" && $scrutinee$1.tag === "Just" && $scrutinee$2.tag === "Just") {
      return ($scrutinee._1 + $scrutinee$1._1 | 0) - $scrutinee$2._1 | 0;
    }
    if ($scrutinee.tag === "Just" && $scrutinee$1 === "Nothing" && $scrutinee$2.tag === "Just") {
      return $scrutinee._1 - $scrutinee$2._1 | 0;
    }
    if ($scrutinee === "Nothing" && $scrutinee$1 === "Nothing" && $scrutinee$2 === "Nothing") {
      return 0 | 0;
    }
    return 42 | 0;
  };
}
