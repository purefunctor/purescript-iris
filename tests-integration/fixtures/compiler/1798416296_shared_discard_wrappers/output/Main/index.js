import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Array_ST from "../Data.Array.ST/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Library from "../Library/index.js";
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
      const len = Data_Array_ST_pushImpl(x, arr);
      const $argument = len * (10 | 0) | 0;
      Data_Array_ST_pushImpl($argument, arr);
    }
    const len$1 = Data_Array_ST_pushImpl(7 | 0, arr);
    Data_Array_ST_pushImpl(len$1, arr);
    const $function$1 = Library.twice(Control_Monad_ST_Internal.bindST);
    const action = /* @__PURE__ */ $function$1(() => {
      return Data_Array_ST_pushImpl(8 | 0, arr);
    })((len$2) => {
      const $argument$1 = len$2 + (10 | 0) | 0;
      return () => {
        return Data_Array_ST_pushImpl($argument$1, arr);
      };
    });
    action();
    return Data_Array_ST_unsafeFreezeImpl(arr);
  });
}
export function destructure(action) {
  return () => {
    const $record = action();
    const left = $record.left;
    const right = $record.right;
    return left - right | 0;
  };
}
export function messages(action) {
  return (emit) => {
    const prefix = (value) => {
      return "Cannot find a matching entry in the current directory: " + value;
    };
    return () => {
      const name = action();
      return emit(prefix(name) + (prefix(name + ".js") + prefix(name + ".purs")))();
    };
  };
}
export function report(lookup) {
  return (emit) => {
    const $action = lookup("index.js");
    return () => {
      const path = $action();
      return emit("Cannot find a matching entry in the current directory. Run the build command first: " + path)();
    };
  };
}
const $specialized0 = /* @__PURE__ */ Library.ignore(Control_Monad_ST_Internal.functorST);
const $specialized1 = /* @__PURE__ */ Library.ignore(Data_Functor.functorFn);
const $specialized2 = /* @__PURE__ */ Library.step(Effect.bindEffect);
