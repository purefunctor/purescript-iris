import * as Control_Semigroupoid from "../Control.Semigroupoid/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Record_Builder from "../Record.Builder/index.js";
import { copyRecord as Record_Builder_copyRecord, unsafeDelete as Record_Builder_unsafeDelete, unsafeInsert as Record_Builder_unsafeInsert, unsafeModify as Record_Builder_unsafeModify, unsafeRename as Record_Builder_unsafeRename } from "../Record.Builder/foreign.js";
export function adjust(f) {
  return /* @__PURE__ */ Control_Semigroupoid.compose(Record_Builder.semigroupoidBuilder)((r1) => Record_Builder_unsafeModify("x")(f)(r1))((r1$1) => Record_Builder_unsafeInsert("y")(7 | 0)(r1$1));
}
export function overwrite(f) {
  return /* @__PURE__ */ $specialized_Control_Semigroupoid_composeFlipped_0((r1) => Record_Builder_unsafeModify("x")(f)(r1))(/* @__PURE__ */ Record_Builder.merge({})({})({ x: 9 | 0 }));
}
export function replace(f) {
  return (n) => {
    return overwrite(f)(Record_Builder_copyRecord({ x: n }));
  };
}
export function handler(f) {
  return (r1) => Record_Builder_unsafeInsert("run")(f)(r1);
}
export function resetHooks(hooks) {
  return /* @__PURE__ */ $specialized_Control_Semigroupoid_composeFlipped_0((r1) => Record_Builder_unsafeInsert("hooks")(hooks)(r1))(/* @__PURE__ */ Record_Builder.merge({})({})({ hooks: [] }));
}
export function config(hooks) {
  return (port) => {
    return resetHooks(hooks)(Record_Builder_copyRecord({ port }));
  };
}
export function configured(port) {
  return config([(q) => initial + q | 0])(port);
}
export function withY(n) {
  return (r1) => Record_Builder_unsafeInsert("y")(n)(r1);
}
export function options(n) {
  return /* @__PURE__ */ $specialized_Control_Semigroupoid_composeFlipped_0((r1) => Record_Builder_unsafeInsert("port")(n)(r1))(/* @__PURE__ */ Record_Builder.modify({})({})(/* @__PURE__ */ $symbol("port"))("Proxy")((section393) => section393 + (1 | 0) | 0));
}
export function reshape(value) {
  return /* @__PURE__ */ $specialized_Control_Semigroupoid_composeFlipped_0((r1) => Record_Builder_unsafeInsert("unused")(value)(r1))(/* @__PURE__ */ $specialized_Control_Semigroupoid_composeFlipped_0((r1$1) => Record_Builder_unsafeRename("x")("y")(r1$1))((r2) => Record_Builder_unsafeDelete("unused")(r2)));
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
const $specialized_Control_Semigroupoid_composeFlipped_0 = /* @__PURE__ */ Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder);
export const initial = /* @__PURE__ */ Data_Functor.map(Data_Functor.functorFn)((section270) => section270 + (1 | 0) | 0)((section278) => section278 * (3 | 0) | 0)(5 | 0);
export const y = "Proxy";
