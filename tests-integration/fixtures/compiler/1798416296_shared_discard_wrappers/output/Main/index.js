import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import "../Data.Array.ST/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Library from "../Library/index.js";
import "../Data.Array.ST/foreign.js";
export function append(xs) {
  const arr = [];
  const $length = xs.length;
  for (let $index = 0; $index < $length; $index++) {
    const x = xs[$index];
    arr.push(x);
  }
  arr.push(3 | 0);
  arr.push(7 | 0);
  return arr;
}
export function callbacks(f) {
  return [
    $specialized_Library_ignore_1(f),
    $specialized_Library_ignore_1((x) => f(x + (1 | 0) | 0)),
    $specialized_Library_ignore_1((x$1) => f(x$1 + (2 | 0) | 0))
  ];
}
export function indexed(xs) {
  const arr = [];
  const $length = xs.length;
  for (let $index = 0; $index < $length; $index++) {
    const x = xs[$index];
    const len = arr.push(x);
    const $argument = /* @__PURE__ */ Math.imul(len, 10 | 0);
    arr.push($argument);
  }
  const len$1 = arr.push(7 | 0);
  arr.push(len$1);
  const $function = Library.twice(Control_Monad_ST_Internal.bindST);
  const action = $function(() => {
    return arr.push(8 | 0);
  })((len$2) => {
    const $argument$1 = len$2 + (10 | 0) | 0;
    return () => {
      return arr.push($argument$1);
    };
  });
  action();
  return arr;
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
const $specialized_Library_ignore_1 = /* @__PURE__ */ Library.ignore(Data_Functor.functorFn);
