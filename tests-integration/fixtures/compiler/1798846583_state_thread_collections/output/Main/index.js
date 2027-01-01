import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Array_ST from "../Data.Array.ST/index.js";
import * as Foreign_Object from "../Foreign.Object/index.js";
import * as Foreign_Object_ST from "../Foreign.Object.ST/index.js";
import { pushImpl as Data_Array_ST_pushImpl, thawImpl as Data_Array_ST_thawImpl, unsafeFreezeImpl as Data_Array_ST_unsafeFreezeImpl, unsafeThawImpl as Data_Array_ST_unsafeThawImpl } from "../Data.Array.ST/foreign.js";
export function empty($unit) {
  return Foreign_Object.runST(Foreign_Object_ST.new);
}
export function build(f) {
  const $action = Foreign_Object_ST.new;
  return Foreign_Object.runST(() => {
    const object = $action();
    const $action$1 = Foreign_Object_ST.poke("first")(f(3 | 0))(object);
    $action$1();
    return Foreign_Object_ST.poke("last")(f(1 | 0))(object)();
  });
}
export function reuse(n) {
  const $action = Data_Array_ST.new;
  const allocate = () => {
    const array = $action();
    Data_Array_ST_pushImpl(n, array);
    return array;
  };
  const $result = () => {
    const a = allocate();
    const b = allocate();
    Data_Array_ST_pushImpl(9 | 0, a);
    const left = Data_Array_ST_unsafeFreezeImpl(a);
    const right = Data_Array_ST_unsafeFreezeImpl(b);
    return {
      left,
      right
    };
  };
  return Control_Monad_ST_Internal.run($result);
}
export function append(f) {
  return (input) => {
    return Data_Array_ST.run(() => {
      const array = Data_Array_ST_unsafeThawImpl(input);
      const $argument = f(3 | 0);
      const size = Data_Array_ST_pushImpl($argument, array);
      const $argument$1 = f(size);
      Data_Array_ST_pushImpl($argument$1, array);
      return array;
    });
  };
}
export function copy(input) {
  return Data_Array_ST.run(() => {
    const array = Data_Array_ST_thawImpl(input);
    Data_Array_ST_pushImpl(19 | 0, array);
    return array;
  });
}
