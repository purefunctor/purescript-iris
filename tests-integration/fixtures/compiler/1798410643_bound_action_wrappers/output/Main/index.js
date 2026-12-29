import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
export function andThen(applyFDict) {
  return (first) => (second) => /* @__PURE__ */ Control_Apply.applySecond(applyFDict)(first)(second);
}
export function ignore(functorFDict) {
  return /* @__PURE__ */ Data_Functor.void(functorFDict);
}
export function paired(make) {
  const first = make(1 | 0);
  const second = make(2 | 0);
  return /* @__PURE__ */ andThen(Effect.applyEffect)(first)(second);
}
export function ignored(make) {
  return /* @__PURE__ */ ignore(Effect.functorEffect)(make(3 | 0));
}
export function sequenced(make) {
  const $action = /* @__PURE__ */ ignore(Effect.functorEffect)(make(4 | 0));
  return () => {
    const $unit = $action();
    return (/* @__PURE__ */ ignore(Effect.functorEffect)(make(5 | 0)))();
  };
}
export function accumulate(n) {
  const $function = Control_Monad_ST_Internal.run;
  return $function(() => {
    let ref = 0 | 0;
    for (let i = 0 | 0; i < n; i++) {
      const $function$1 = ignore(Control_Monad_ST_Internal.functorST);
      (/* @__PURE__ */ $function$1(() => {
        const section214 = ref;
        const $value = section214 + i | 0;
        return ref = $value;
      }))();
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
    return (/* @__PURE__ */ andThen(Control_Monad_ST_Internal.applyST)(step)(/* @__PURE__ */ andThen(Control_Monad_ST_Internal.applyST)(step)(read)))();
  });
}
