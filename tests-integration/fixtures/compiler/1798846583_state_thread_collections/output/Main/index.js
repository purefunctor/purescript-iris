import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import "../Data.Array.ST/index.js";
import "../Foreign.Object/index.js";
import "../Foreign.Object.ST/index.js";
import * as Foreign_Object_ST_Unsafe from "../Foreign.Object.ST.Unsafe/index.js";
import { cloneImpl as Data_Array_ST_cloneImpl, freezeImpl as Data_Array_ST_freezeImpl, lengthImpl as Data_Array_ST_lengthImpl, thawImpl as Data_Array_ST_thawImpl } from "../Data.Array.ST/foreign.js";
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
  const array = Data_Array_ST_thawImpl(input);
  array.push(19 | 0);
  return array;
}
export function snapshots(input) {
  const source = Data_Array_ST_thawImpl(input);
  const target = Data_Array_ST_cloneImpl(source);
  source.push(7 | 0);
  const frozen = Data_Array_ST_freezeImpl(source);
  source.push(11 | 0);
  target.push(13 | 0);
  const size = Data_Array_ST_lengthImpl(source);
  const cloned = target;
  return {
    frozen,
    cloned,
    size
  };
}
export function views(n) {
  const object = {};
  const $action = Foreign_Object_ST_Unsafe.unsafeFreeze(object);
  const live = $action();
  const $action$1 = Foreign_Object__copyST(object);
  const frozen = $action$1();
  object["n"] = n;
  return {
    live,
    frozen
  };
}
