import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import "../Effect/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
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
  const $action = make(3 | 0);
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
export function twice(n) {
  const $function = Control_Monad_ST_Internal.run;
  return $function(() => {
    let ref = n;
    const step = () => {
      const section167 = ref;
      const $value = section167 + (1 | 0) | 0;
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
