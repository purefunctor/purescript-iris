import "../Control.Monad.ST.Internal/index.js";
import * as Data_Function from "../Data.Function/index.js";
import "../Data.Functor/index.js";
import "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function range(ref) {
  return (step) => {
    const left = step(Data_Unit.unit);
    const modifyFunction = (right) => {
      return left + right | 0;
    };
    const $body = Data_Function.const(() => {
      const value = ref.value;
      const $value = modifyFunction(value);
      ref.value = $value;
      return Data_Unit.unit;
    });
    return () => {
      for (let $index = 0 | 0; $index < (3 | 0); $index++) {
        $body($index)();
      }
      return Data_Unit.unit;
    };
  };
}
export function each(ref) {
  return (xs) => {
    const $body = Data_Function.const(() => {
      const section118 = ref.value;
      const $value = section118 + (1 | 0) | 0;
      ref.value = $value;
      return Data_Unit.unit;
    });
    return () => {
      const $length = xs.length;
      for (let $index = 0; $index < $length; $index++) {
        $body(xs[$index])();
      }
      return Data_Unit.unit;
    };
  };
}
