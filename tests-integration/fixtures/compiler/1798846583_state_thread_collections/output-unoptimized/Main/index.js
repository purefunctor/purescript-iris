import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Array_ST from "../Data.Array.ST/index.js";
import * as Foreign_Object from "../Foreign.Object/index.js";
import "../Foreign.Object.ST/index.js";
import "../Foreign.Object.ST.Unsafe/index.js";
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
    const $action = Data_Array_ST.push(n)(array);
    $action();
    return array;
  };
  const $result = () => {
    const a = allocate();
    const b = allocate();
    const $action$1 = Data_Array_ST.push(9 | 0)(a);
    $action$1();
    const $action$2 = Data_Array_ST.unsafeFreeze(a);
    const left = $action$2();
    const $action$3 = Data_Array_ST.unsafeFreeze(b);
    const right = $action$3();
    return {
      left,
      right
    };
  };
  return Control_Monad_ST_Internal.run($result);
}
export function append(f) {
  return (input) => {
    const $action = Data_Array_ST.unsafeThaw(input);
    const array = $action();
    const $action$1 = Data_Array_ST.push(f(3 | 0))(array);
    const size = $action$1();
    const $action$2 = Data_Array_ST.push(f(size))(array);
    $action$2();
    return array;
  };
}
export function copy(input) {
  const $action = Data_Array_ST.thaw(input);
  const array = $action();
  const $action$1 = Data_Array_ST.push(19 | 0)(array);
  $action$1();
  return array;
}
export function snapshots(input) {
  const $action = Data_Array_ST.thaw(input);
  const source = $action();
  const $action$1 = Data_Array_ST.clone(source);
  const target = $action$1();
  const $action$2 = Data_Array_ST.push(7 | 0)(source);
  $action$2();
  const $action$3 = Data_Array_ST.freeze(source);
  const frozen = $action$3();
  const $action$4 = Data_Array_ST.push(11 | 0)(source);
  $action$4();
  const $action$5 = Data_Array_ST.push(13 | 0)(target);
  $action$5();
  const $action$6 = Data_Array_ST.length(source);
  const size = $action$6();
  const $action$7 = Data_Array_ST.unsafeFreeze(target);
  const cloned = $action$7();
  return {
    frozen,
    cloned,
    size
  };
}
export function views(n) {
  const object = {};
  const live = object;
  const $action = Foreign_Object.freezeST(object);
  const frozen = $action();
  object["n"] = n;
  return {
    live,
    frozen
  };
}
export function deferred(read) {
  const $action = Data_Array_ST.thaw(read(1 | 0));
  return () => {
    const target = $action();
    return Data_Array_ST.freeze(target)();
  };
}
export function prepend(n) {
  const $action = Data_Array_ST.unsafeThaw([n]);
  const array = $action();
  const $action$1 = Data_Array_ST.unshift(12 | 0)(array);
  $action$1();
  let size;
  const $action$2 = Data_Array_ST.unsafeFreeze(array);
  const mapValue = $action$2();
  size = mapValue.length;
  const $action$3 = Data_Array_ST.push(size)(array);
  $action$3();
  return Data_Array_ST.unsafeFreeze(array)();
}
