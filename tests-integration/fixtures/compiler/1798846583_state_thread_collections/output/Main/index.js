import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import "../Data.Array.ST/index.js";
import "../Foreign.Object/index.js";
import * as Foreign_Object_ST from "../Foreign.Object.ST/index.js";
import { thawImpl as Data_Array_ST_thawImpl } from "../Data.Array.ST/foreign.js";
export function empty($unit) {
  return {};
}
export function build(f) {
  const object = {};
  const $action = Foreign_Object_ST.poke("first")(f(3 | 0))(object);
  $action();
  return Foreign_Object_ST.poke("last")(f(1 | 0))(object)();
}
export function reuse(n) {
  const allocate = () => {
    const array = [];
    array.push(n);
    return array;
  };
  const $result = () => {
    const a = allocate();
    const b = allocate();
    a.push(9 | 0);
    const left = a;
    const right = b;
    return {
      left,
      right
    };
  };
  return Control_Monad_ST_Internal.run($result);
}
export function append(f) {
  return (input) => {
    const array = input;
    const $argument = f(3 | 0);
    const size = array.push($argument);
    const $argument$1 = f(size);
    array.push($argument$1);
    return array;
  };
}
export function copy(input) {
  const array = Data_Array_ST_thawImpl(input);
  array.push(19 | 0);
  return array;
}
