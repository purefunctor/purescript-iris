import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Array from "../Data.Array/index.js";
import "../Data.Array.ST/index.js";
import "../Foreign.Object/index.js";
import "../Foreign.Object.ST/index.js";
import "../Foreign.Object.ST.Unsafe/index.js";
import { unshiftAllImpl as Data_Array_ST_unshiftAllImpl } from "../Data.Array.ST/foreign.js";
import { _copyST as Foreign_Object__copyST } from "../Foreign.Object/foreign.js";
export function empty($unit) {
  return {};
}
export function build(f) {
  const object = {};
  const $value = f(3 | 0);
  object["first"] = $value;
  const $value$1 = f(1 | 0);
  object["last"] = $value$1;
  return object;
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
  const array = input.slice();
  array.push(19 | 0);
  return array;
}
export function snapshots(input) {
  const source = input.slice();
  const target = source.slice();
  source.push(7 | 0);
  const frozen = source.slice();
  source.push(11 | 0);
  target.push(13 | 0);
  const size = source.length;
  const cloned = target;
  return {
    frozen,
    cloned,
    size
  };
}
export function views(n) {
  const object = {};
  const live = object;
  const $action = Foreign_Object__copyST(object);
  const frozen = $action();
  object["n"] = n;
  return {
    live,
    frozen
  };
}
export function deferred(read) {
  const $array = read(1 | 0);
  return () => {
    const target = $array.slice();
    return target.slice();
  };
}
export function prepend(n) {
  const $array = [n];
  const array = $array;
  const $argument = [12 | 0];
  Data_Array_ST_unshiftAllImpl($argument, array);
  const $function = Data_Array.length;
  let size;
  size = $function(array);
  array.push(size);
  return array;
}
