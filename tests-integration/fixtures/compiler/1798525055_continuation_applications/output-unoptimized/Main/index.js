import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Control_Monad_Cont from "../Control.Monad.Cont/index.js";
import * as Control_Monad_Cont_Trans from "../Control.Monad.Cont.Trans/index.js";
import * as Data_Identity from "../Data.Identity/index.js";
export function nested(n) {
  return Control_Monad_Cont.runCont(bindContTIntIdentityDictBind(Control_Monad_Cont.cont((k) => k(n + (1 | 0) | 0)))((a) => bindContTIntIdentityDictBind(Control_Monad_Cont.cont((k$1) => k$1(/* @__PURE__ */ Math.imul(a, 3 | 0))))((b) => applicativeContTIntIdentityDictPure(a + b | 0))))(categoryFunctionDictIdentity);
}
export function twice(n) {
  return Control_Monad_Cont.runCont(bindContTIntIdentityDictBind(Control_Monad_Cont.cont((k) => k(n) + k(n + (2 | 0) | 0) | 0))((a) => applicativeContTIntIdentityDictPure(/* @__PURE__ */ Math.imul(a, 3 | 0))))(categoryFunctionDictIdentity);
}
export function observe(f) {
  return Control_Monad_Cont.runCont(bindContTIntIdentityDictBind(Control_Monad_Cont.cont((k) => k(f(7 | 0))))((a) => bindContTIntIdentityDictBind(Control_Monad_Cont.cont((k$1) => k$1(2 | 0) + k$1(5 | 0) | 0))((b) => applicativeContTIntIdentityDictPure(a + f(b) | 0))))(categoryFunctionDictIdentity);
}
export function skip(f) {
  return Control_Monad_Cont.runCont(bindContTIntIdentityDictBind(Control_Monad_Cont.cont(($function) => 42 | 0))(($argument0) => applicativeContTIntIdentityDictPure(f(0 | 0))))(categoryFunctionDictIdentity);
}
export function contains(s) {
  return (f) => {
    return s.has(Control_Monad_Cont.runCont(bindContTIntIdentityDictBind(Control_Monad_Cont.cont((k) => k(f(1 | 0))))((a) => applicativeContTIntIdentityDictPure(/* @__PURE__ */ Math.imul(a, a))))(categoryFunctionDictIdentity));
  };
}
export function send(r) {
  return (f) => {
    return r.emit(f(2 | 0), Control_Monad_Cont.runCont(bindContTIntIdentityDictBind(Control_Monad_Cont.cont((k) => k(f(3 | 0))))((a) => applicativeContTIntIdentityDictPure(a + a | 0)))(categoryFunctionDictIdentity));
  };
}
const bindContTIntIdentityDict = /* @__PURE__ */ Control_Monad_Cont_Trans.bindContT(Data_Identity.bindIdentity);
const applicativeContTIntIdentityDict = /* @__PURE__ */ Control_Monad_Cont_Trans.applicativeContT(Data_Identity.applicativeIdentity);
const categoryFunctionDictIdentity = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
const bindContTIntIdentityDictBind = /* @__PURE__ */ Control_Bind.bind(bindContTIntIdentityDict);
const applicativeContTIntIdentityDictPure = /* @__PURE__ */ Control_Applicative.pure(applicativeContTIntIdentityDict);
