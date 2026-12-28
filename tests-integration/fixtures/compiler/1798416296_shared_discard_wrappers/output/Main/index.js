import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Array_ST from "../Data.Array.ST/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Library from "../Library/index.js";
import { bind_ as Control_Monad_ST_Internal_bind_ } from "../Control.Monad.ST.Internal/foreign.js";
import { pushImpl as Data_Array_ST_pushImpl, unsafeFreezeImpl as Data_Array_ST_unsafeFreezeImpl } from "../Data.Array.ST/foreign.js";
export function append(xs) {
  const $function = Control_Monad_ST_Internal.run;
  const $action = Data_Array_ST.new;
  return $function(() => {
    const arr = $action();
    const $length = xs.length;
    for (let $index = 0; $index < $length; $index++) {
      const x = xs[$index];
      Data_Array_ST_pushImpl(x, arr);
    }
    Data_Array_ST_pushImpl(3 | 0, arr);
    Data_Array_ST_pushImpl(7 | 0, arr);
    return Data_Array_ST_unsafeFreezeImpl(arr);
  });
}
export function callbacks(f) {
  return [
    /* @__PURE__ */ $specialized1(f),
    /* @__PURE__ */ $specialized1((x) => f(x + (1 | 0) | 0)),
    /* @__PURE__ */ $specialized1((x$1) => f(x$1 + (2 | 0) | 0))
  ];
}
export function indexed(xs) {
  const $function = Control_Monad_ST_Internal.run;
  const $action = Data_Array_ST.new;
  return $function(() => {
    const arr = $action();
    const $length = xs.length;
    for (let $index = 0; $index < $length; $index++) {
      const x = xs[$index];
      (/* @__PURE__ */ Control_Monad_ST_Internal_bind_(() => {
        return Data_Array_ST_pushImpl(x, arr);
      })((len) => {
        const $argument = len * (10 | 0) | 0;
        const action = () => {
          return Data_Array_ST_pushImpl($argument, arr);
        };
        return () => {
          action();
          return Data_Unit.unit;
        };
      }))();
    }
    return Data_Array_ST_unsafeFreezeImpl(arr);
  });
}
const $specialized1 = /* @__PURE__ */ Library.ignore(Data_Functor.functorFn);
