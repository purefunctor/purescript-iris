import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
export function andThen(applyFDict) {
  return (first) => (second) => /* @__PURE__ */ Control_Apply.applySecond(applyFDict)(first)(second);
}
export function ignore(functorFDict) {
  return /* @__PURE__ */ Data_Functor.void(functorFDict);
}
export function paired(make) {
  const first = make(1 | 0);
  const second = make(2 | 0);
  return () => {
    first();
    return second();
  };
}
export function ignored(make) {
  const action = make(3 | 0);
  return () => {
    action();
    return Data_Unit.unit;
  };
}
export function sequenced(make) {
  const action = make(4 | 0);
  return () => {
    action();
    const action$1 = make(5 | 0);
    action$1();
    return Data_Unit.unit;
  };
}
export function accumulate(n) {
  const $function = Control_Monad_ST_Internal.run;
  return $function(() => {
    let ref = 0 | 0;
    for (let i = 0 | 0; i < n; i++) {
      const section214 = ref;
      const $value = section214 + i | 0;
      ref = $value;
    }
    return ref;
  });
}
export function twice(n) {
  const $function = Control_Monad_ST_Internal.run;
  return $function(() => {
    let ref = n;
    const step = () => {
      const section259 = ref;
      const $value = section259 + (1 | 0) | 0;
      return ref = $value;
    };
    const read = () => {
      return ref;
    };
    const second = () => {
      step();
      return read();
    };
    step();
    return second();
  });
}
