import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Category from "../Control.Category/index.js";
import "../Control.Monad.Cont/index.js";
import * as Control_Monad_Cont_Trans from "../Control.Monad.Cont.Trans/index.js";
import * as Data_Identity from "../Data.Identity/index.js";
export function nested(n) {
  const composeArgument = n + (1 | 0) | 0;
  return composeArgument + /* @__PURE__ */ Math.imul(composeArgument, 3 | 0) | 0;
}
export function twice(n) {
  return /* @__PURE__ */ Math.imul(n, 3 | 0) + /* @__PURE__ */ Math.imul(n + (2 | 0) | 0, 3 | 0) | 0;
}
export function observe(f) {
  const composeArgument = f(7 | 0);
  return (composeArgument + f(2 | 0) | 0) + (composeArgument + f(5 | 0) | 0) | 0;
}
export function skip(f) {
  return 42 | 0;
}
export function contains(s) {
  return (f) => {
    const $function = s.has;
    const composeArgument = f(1 | 0);
    const $result = /* @__PURE__ */ Math.imul(composeArgument, composeArgument);
    return $function($result);
  };
}
export function send(r) {
  return (f) => {
    const $function = r.emit;
    const $argument = f(2 | 0);
    const composeArgument = f(3 | 0);
    const $result = composeArgument + composeArgument | 0;
    return $function($argument, $result);
  };
}
const bindContTIntIdentityDict = /* @__PURE__ */ Control_Monad_Cont_Trans.bindContT(Data_Identity.bindIdentity);
const applicativeContTIntIdentityDict = /* @__PURE__ */ Control_Monad_Cont_Trans.applicativeContT(Data_Identity.applicativeIdentity);
const categoryFunctionDictIdentity = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
const bindContTIntIdentityDictBind = /* @__PURE__ */ Control_Bind.bind(bindContTIntIdentityDict);
const applicativeContTIntIdentityDictPure = /* @__PURE__ */ Control_Applicative.pure(applicativeContTIntIdentityDict);
