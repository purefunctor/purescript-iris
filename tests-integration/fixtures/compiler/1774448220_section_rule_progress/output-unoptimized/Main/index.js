import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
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
  return (mb) => (t) => (f) => Control_Bind.bind(bindMDict)(mb)((b) => b ? t : f);
}
export function lift2(applyFDict) {
  return (f) => (fa) => (fb) => Control_Apply.apply(applyFDict)(Data_Functor.map(applyFDict.Functor0())(f)(fa))(fb);
}
export function liftIfM(applyFDict) {
  return (bindMDict) => {
    return (p) => (x) => (y) => lift2(applyFDict)(ifM(bindMDict)(p))(x)(y);
  };
}
export function appendM(monadRecMDict) {
  return (applicativeFDict) => {
    return (semigroupFADict) => {
      return (xs) => (f) => Control_Bind.bind(monadRecMDict.Bind1())(f)((x) => loop(monadRecMDict.Applicative0())(append(semigroupFADict)(xs)(Control_Applicative.pure(applicativeFDict)(x))));
    };
  };
}
export function loop(applicativeMDict) {
  return (a) => Control_Applicative.pure(applicativeMDict)({
    tag: "Loop",
    _1: a
  });
}
export function done(applicativeMDict) {
  return (b) => Control_Applicative.pure(applicativeMDict)({
    tag: "Done",
    _1: b
  });
}
function whileM_(monadRecMDict) {
  return (applicativeFDict) => {
    return (monoidFADict) => {
      return (p) => (f) => tailRecM(monadRecMDict)(liftIfM(Control_Apply.applyFn)(monadRecMDict.Bind1())(p)((section417) => appendM(monadRecMDict)(applicativeFDict)(monoidFADict.Semigroup0())(section417)(f))(done(monadRecMDict.Applicative0())))(mempty(monoidFADict));
    };
  };
}
export { whileM_ as "whileM'" };
