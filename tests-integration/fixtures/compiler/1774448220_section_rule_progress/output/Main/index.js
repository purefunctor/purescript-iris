import * as Control_Apply from "../Control.Apply/index.js";
export const Done = ($value0) => ({
  tag: "Done",
  _1: $value0
});
export const Loop = ($value0) => ({
  tag: "Loop",
  _1: $value0
});
export function append(dictionary) {
  return dictionary.append;
}
export function mempty(dictionary) {
  return dictionary.mempty;
}
export function tailRecM(dictionary) {
  return dictionary.tailRecM;
}
export function ifM(bindMDict) {
  return (mb) => (t) => (f) => bindMDict.bind(mb)((b) => b ? t : f);
}
export function lift2(applyFDict) {
  return (f) => (fa) => (fb) => applyFDict.apply(applyFDict.Functor0().map(f)(fa))(fb);
}
export function liftIfM(applyFDict) {
  return (bindMDict) => {
    return (p) => (x) => (y) => lift2(applyFDict)(ifM(bindMDict)(p))(x)(y);
  };
}
export function appendM(monadRecMDict) {
  return (applicativeFDict) => {
    return (semigroupFADict) => {
      return (xs) => (f) => monadRecMDict.Bind1().bind(f)((x) => loop(monadRecMDict.Applicative0())(semigroupFADict.append(xs)(applicativeFDict.pure(x))));
    };
  };
}
export function loop(applicativeMDict) {
  return (a) => applicativeMDict.pure({
    tag: "Loop",
    _1: a
  });
}
export function done(applicativeMDict) {
  return (b) => applicativeMDict.pure({
    tag: "Done",
    _1: b
  });
}
function whileM_(monadRecMDict) {
  return (applicativeFDict) => {
    return (monoidFADict) => {
      return (p) => (f) => monadRecMDict.tailRecM(liftIfM(Control_Apply.applyFn)(monadRecMDict.Bind1())(p)((section417) => appendM(monadRecMDict)(applicativeFDict)(monoidFADict.Semigroup0())(section417)(f))(done(monadRecMDict.Applicative0())))(monoidFADict.mempty);
    };
  };
}
export { whileM_ as "whileM'" };
