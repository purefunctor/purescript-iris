import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Control_Monad_Cont from "../Control.Monad.Cont/index.js";
import * as Control_Monad_Cont_Trans from "../Control.Monad.Cont.Trans/index.js";
import * as Data_Identity from "../Data.Identity/index.js";
export function nested(n) {
  return Control_Monad_Cont.runCont(/* @__PURE__ */ bindContTIntIdentityDictBind((c) => /* @__PURE__ */ c(n + (1 | 0) | 0))((a) => /* @__PURE__ */ bindContTIntIdentityDictBind((c$1) => /* @__PURE__ */ c$1(a * (3 | 0) | 0))((b) => /* @__PURE__ */ applicativeContTIntIdentityDictPure(a + b | 0))))(categoryFunctionDictIdentity);
}
export function twice(n) {
  return Control_Monad_Cont.runCont(/* @__PURE__ */ bindContTIntIdentityDictBind((c) => /* @__PURE__ */ c(n) + /* @__PURE__ */ c(n + (2 | 0) | 0) | 0)((a) => /* @__PURE__ */ applicativeContTIntIdentityDictPure(a * (3 | 0) | 0)))(categoryFunctionDictIdentity);
}
export function observe(f) {
  return Control_Monad_Cont.runCont(/* @__PURE__ */ bindContTIntIdentityDictBind((c) => /* @__PURE__ */ c(f(7 | 0)))((a) => /* @__PURE__ */ bindContTIntIdentityDictBind((c$1) => /* @__PURE__ */ c$1(2 | 0) + /* @__PURE__ */ c$1(5 | 0) | 0)((b) => /* @__PURE__ */ applicativeContTIntIdentityDictPure(a + f(b) | 0))))(categoryFunctionDictIdentity);
}
export function skip(f) {
  return Control_Monad_Cont.runCont(/* @__PURE__ */ bindContTIntIdentityDictBind((c) => 42 | 0)(($argument0) => /* @__PURE__ */ applicativeContTIntIdentityDictPure(f(0 | 0))))(categoryFunctionDictIdentity);
}
export function contains(s) {
  return (f) => {
    return s.has(Control_Monad_Cont.runCont(/* @__PURE__ */ bindContTIntIdentityDictBind((c) => /* @__PURE__ */ c(f(1 | 0)))((a) => /* @__PURE__ */ applicativeContTIntIdentityDictPure(a * a | 0)))(categoryFunctionDictIdentity));
  };
}
export function send(r) {
  return (f) => {
    return r.emit(f(2 | 0), Control_Monad_Cont.runCont(/* @__PURE__ */ bindContTIntIdentityDictBind((c) => /* @__PURE__ */ c(f(3 | 0)))((a) => /* @__PURE__ */ applicativeContTIntIdentityDictPure(a + a | 0)))(categoryFunctionDictIdentity));
  };
}
const bindContTIntIdentityDict = /* @__PURE__ */ Control_Monad_Cont_Trans.bindContT(Data_Identity.bindIdentity);
const applicativeContTIntIdentityDict = /* @__PURE__ */ Control_Monad_Cont_Trans.applicativeContT(Data_Identity.applicativeIdentity);
const categoryFunctionDictIdentity = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
const bindContTIntIdentityDictBind = /* @__PURE__ */ Control_Bind.bind(bindContTIntIdentityDict);
const applicativeContTIntIdentityDictPure = /* @__PURE__ */ Control_Applicative.pure(applicativeContTIntIdentityDict);
