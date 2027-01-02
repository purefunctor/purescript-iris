import "../Control.Monad.ST.Internal/index.js";
import "../Data.Function/index.js";
import "../Data.Functor/index.js";
import "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function range(ref) {
  return (step) => {
    const left = step(Data_Unit.unit);
    const modifyFunction = (right) => {
      return left + right | 0;
    };
    return () => {
      for (let $index = 0 | 0; $index < (3 | 0); $index++) {
        const value = ref.value;
        const $value = modifyFunction(value);
        ref.value = $value;
      }
      return Data_Unit.unit;
    };
  };
}
export function each(ref) {
  return (xs) => {
    const a = () => {
      const section118 = ref.value;
      const $value = section118 + (1 | 0) | 0;
      ref.value = $value;
      return Data_Unit.unit;
    };
    const $result = ($b) => a;
    return () => {
      const $length = xs.length;
      for (let $index = 0; $index < $length; $index++) {
        $result(xs[$index])();
      }
      return Data_Unit.unit;
    };
  };
}
