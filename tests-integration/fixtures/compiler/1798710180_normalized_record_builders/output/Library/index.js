import "../Control.Semigroupoid/index.js";
import "../Data.Functor/index.js";
import "../Record.Builder/index.js";
import * as Record_Unsafe_Union from "../Record.Unsafe.Union/index.js";
import { unsafeDelete as Record_Builder_unsafeDelete, unsafeInsert as Record_Builder_unsafeInsert, unsafeModify as Record_Builder_unsafeModify, unsafeRename as Record_Builder_unsafeRename } from "../Record.Builder/foreign.js";
export function adjust(f) {
  return (x) => {
    const r1 = Record_Builder_unsafeInsert("y")(7 | 0)(x);
    return Record_Builder_unsafeModify("x")(f)(r1);
  };
}
export function overwrite(f) {
  return ((g) => (x) => g(Record_Builder_unsafeModify("x")(f)(x)))(((r1) => (r2) => Record_Unsafe_Union.unsafeUnionFn(r1, r2))({ x: 9 | 0 }));
}
export function replace(f) {
  return (n) => {
    const x = f(n);
    return { x: 9 | 0 };
  };
}
export function handler(f) {
  return (r1) => Record_Builder_unsafeInsert("run")(f)(r1);
}
export function resetHooks(hooks) {
  return ((g) => (x) => g(Record_Builder_unsafeInsert("hooks")(hooks)(x)))(((r1) => (r2) => Record_Unsafe_Union.unsafeUnionFn(r1, r2))({ hooks: [] }));
}
export function config(hooks) {
  return (port) => {
    return {
      port,
      hooks: []
    };
  };
}
export function configured(port) {
  return config([(q) => initial + q | 0])(port);
}
export function withY(n) {
  return (r1) => Record_Builder_unsafeInsert("y")(n)(r1);
}
export function options(n) {
  return ((g) => (x) => g(Record_Builder_unsafeInsert("port")(n)(x)))(((f) => (r1) => Record_Builder_unsafeModify("port")(f)(r1))((section393) => section393 + (1 | 0) | 0));
}
export function reshape(value) {
  return (x) => {
    const x$1 = Record_Builder_unsafeInsert("unused")(value)(x);
    const r2 = Record_Builder_unsafeRename("x")("y")(x$1);
    return Record_Builder_unsafeDelete("unused")(r2);
  };
}
export const initial = 16 | 0;
export const y = "Proxy";
