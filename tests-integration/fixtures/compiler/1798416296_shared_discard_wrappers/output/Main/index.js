import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import "../Data.Array.ST/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Library from "../Library/index.js";
import { map_ as Control_Monad_ST_Internal_map_ } from "../Control.Monad.ST.Internal/foreign.js";
import "../Data.Array.ST/foreign.js";
export function append(xs) {
  const arr = [];
  const $length = xs.length;
  for (let $index = 0; $index < $length; $index++) {
    const x = xs[$index];
    $specialized_Library_ignore_0(() => {
      return arr.push(x);
    })();
  }
  const $action = $specialized_Library_ignore_0(() => {
    return arr.push(3 | 0);
  });
  $action();
  const $action$1 = $specialized_Library_ignore_0(() => {
    return arr.push(7 | 0);
  });
  $action$1();
  return arr;
}
export function callbacks(f) {
  return [
    $specialized_Library_ignore_1(f),
    (x) => {
      const $b = f(x + (1 | 0) | 0);
      return Data_Unit.unit;
    },
    (x$1) => {
      const $b$1 = f(x$1 + (2 | 0) | 0);
      return Data_Unit.unit;
    }
  ];
}
export function indexed(xs) {
  const arr = [];
  const $length = xs.length;
  for (let $index = 0; $index < $length; $index++) {
    const x = xs[$index];
    const len = arr.push(x);
    const $argument = /* @__PURE__ */ Math.imul(len, 10 | 0);
    const action = () => {
      return arr.push($argument);
    };
    Control_Monad_ST_Internal_map_(($b) => Data_Unit.unit)(action)();
  }
  const action$1 = () => {
    const len$1 = arr.push(7 | 0);
    return arr.push(len$1);
  };
  const $result = Control_Monad_ST_Internal_map_(($b$1) => Data_Unit.unit)(action$1);
  $result();
  const $function = Library.twice(Control_Monad_ST_Internal.bindST);
  const $action = $specialized_Library_ignore_0($function(() => {
    return arr.push(8 | 0);
  })((len$2) => {
    const $argument$1 = len$2 + (10 | 0) | 0;
    return () => {
      return arr.push($argument$1);
    };
  }));
  $action();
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
const $specialized_Library_ignore_0 = /* @__PURE__ */ Library.ignore(Control_Monad_ST_Internal.functorST);
const $specialized_Library_ignore_1 = /* @__PURE__ */ Library.ignore(Data_Functor.functorFn);
