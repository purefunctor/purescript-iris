import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
export function andThen(applyFDict) {
  return (first) => (second) => Control_Apply.applySecond(applyFDict)(first)(second);
}
export function ignore(functorFDict) {
  return Data_Functor.void(functorFDict);
}
export function paired(make) {
  const first = make(1 | 0);
  const second = make(2 | 0);
  return andThen(Effect.applyEffect)(first)(second);
}
export function ignored(make) {
  return ignore(Effect.functorEffect)(make(3 | 0));
}
export function sequenced(make) {
  const $action = ignore(Effect.functorEffect)(make(4 | 0));
  return () => {
    $action();
    return ignore(Effect.functorEffect)(make(5 | 0))();
  };
}
export function accumulate(n) {
  let ref = 0 | 0;
  for (let i = 0 | 0; i < n; i++) {
    const $function = ignore(Control_Monad_ST_Internal.functorST);
    $function(() => {
      const section214 = ref;
      const $value = section214 + i | 0;
      return ref = $value;
    })();
  }
  return ref;
}
export function twice(n) {
  let ref = n;
  const step = () => {
    const section259 = ref;
    const $value = section259 + (1 | 0) | 0;
    return ref = $value;
  };
  const read = () => {
    return ref;
  };
  return andThen(Control_Monad_ST_Internal.applyST)(step)(andThen(Control_Monad_ST_Internal.applyST)(step)(read))();
}
