import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Array_ST from "../Data.Array.ST/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Library from "../Library/index.js";
export function append(xs) {
  const arr = [];
  const $length = xs.length;
  for (let $index = 0; $index < $length; $index++) {
    const x = xs[$index];
    Library.ignore(Control_Monad_ST_Internal.functorST)(Data_Array_ST.push(x)(arr))();
  }
  const $action = Library.ignore(Control_Monad_ST_Internal.functorST)(Data_Array_ST.push(3 | 0)(arr));
  $action();
  const $action$1 = Library.ignore(Control_Monad_ST_Internal.functorST)(Data_Array_ST.push(7 | 0)(arr));
  $action$1();
  return Data_Array_ST.unsafeFreeze(arr)();
}
export function callbacks(f) {
  return [
    Library.ignore(Data_Functor.functorFn)(f),
    Library.ignore(Data_Functor.functorFn)((x) => f(x + (1 | 0) | 0)),
    Library.ignore(Data_Functor.functorFn)((x$1) => f(x$1 + (2 | 0) | 0))
  ];
}
export function indexed(xs) {
  const arr = [];
  const $length = xs.length;
  for (let $index = 0; $index < $length; $index++) {
    const x = xs[$index];
    const first = Data_Array_ST.push(x)(arr);
    Library.step(Control_Monad_ST_Internal.bindST)(first)((len) => {
      const action = Data_Array_ST.push(/* @__PURE__ */ Math.imul(len, 10 | 0))(arr);
      return Library.ignore(Control_Monad_ST_Internal.functorST)(action);
    })();
  }
  const $action = Library.ignore(Control_Monad_ST_Internal.functorST)(Library.step(Control_Monad_ST_Internal.bindST)(Data_Array_ST.push(7 | 0)(arr))((len$1) => Data_Array_ST.push(len$1)(arr)));
  $action();
  const $action$1 = Library.ignore(Control_Monad_ST_Internal.functorST)(Library.twice(Control_Monad_ST_Internal.bindST)(Data_Array_ST.push(8 | 0)(arr))((len$2) => Data_Array_ST.push(len$2 + (10 | 0) | 0)(arr)));
  $action$1();
  return Data_Array_ST.unsafeFreeze(arr)();
}
export function destructure(action) {
  return Library.step(Effect.bindEffect)(action)(($record) => {
    const left = $record.left;
    const right = $record.right;
    const $value = left - right | 0;
    return () => {
      return $value;
    };
  });
}
export function messages(action) {
  return (emit) => {
    const prefix = (value) => {
      return "Cannot find a matching entry in the current directory: " + value;
    };
    return Library.step(Effect.bindEffect)(action)((name) => emit(prefix(name) + (prefix(name + ".js") + prefix(name + ".purs"))));
  };
}
export function report(lookup) {
  return (emit) => {
    return Library.step(Effect.bindEffect)(lookup("index.js"))((path) => emit("Cannot find a matching entry in the current directory. Run the build command first: " + path));
  };
}
