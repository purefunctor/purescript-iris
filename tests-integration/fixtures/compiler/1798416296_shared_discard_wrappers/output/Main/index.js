import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Array_ST from "../Data.Array.ST/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Library from "../Library/index.js";
export function append(xs) {
  const $function = Control_Monad_ST_Internal.run;
  const $action = Data_Array_ST.new;
  return $function(() => {
    const arr = $action();
    const $length = xs.length;
    for (let $index = 0; $index < $length; $index++) {
      const x = xs[$index];
      (/* @__PURE__ */ $specialized0(Data_Array_ST.push(x)(arr)))();
    }
    const $action$1 = /* @__PURE__ */ $specialized0(Data_Array_ST.push(3 | 0)(arr));
    const $unit = $action$1();
    const $action$2 = /* @__PURE__ */ $specialized0(Data_Array_ST.push(7 | 0)(arr));
    const $unit$1 = $action$2();
    return Data_Array_ST.unsafeFreeze(arr)();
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
      const first = Data_Array_ST.push(x)(arr);
      (/* @__PURE__ */ Library.step(Control_Monad_ST_Internal.bindST)(first)((len) => {
        const action = Data_Array_ST.push(len * (10 | 0) | 0)(arr);
        return /* @__PURE__ */ $specialized0(action);
      }))();
    }
    const $action$1 = /* @__PURE__ */ $specialized0(/* @__PURE__ */ Library.step(Control_Monad_ST_Internal.bindST)(Data_Array_ST.push(7 | 0)(arr))((len$1) => Data_Array_ST.push(len$1)(arr)));
    const $unit = $action$1();
    const $action$2 = /* @__PURE__ */ $specialized0(/* @__PURE__ */ Library.twice(Control_Monad_ST_Internal.bindST)(Data_Array_ST.push(8 | 0)(arr))((len$2) => Data_Array_ST.push(len$2 + (10 | 0) | 0)(arr)));
    const $unit$1 = $action$2();
    return Data_Array_ST.unsafeFreeze(arr)();
  });
}
export function destructure(action) {
  return /* @__PURE__ */ $specialized2(action)(($record) => {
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
    return /* @__PURE__ */ $specialized2(action)((name) => emit(prefix(name) + (prefix(name + ".js") + prefix(name + ".purs"))));
  };
}
export function report(lookup) {
  return (emit) => {
    return /* @__PURE__ */ $specialized2(lookup("index.js"))((path) => emit("Cannot find a matching entry in the current directory. Run the build command first: " + path));
  };
}
const $specialized0 = /* @__PURE__ */ Library.ignore(Control_Monad_ST_Internal.functorST);
const $specialized1 = /* @__PURE__ */ Library.ignore(Data_Functor.functorFn);
const $specialized2 = /* @__PURE__ */ Library.step(Effect.bindEffect);
