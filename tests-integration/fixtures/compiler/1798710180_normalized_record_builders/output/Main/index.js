import * as Control_Category from "../Control.Category/index.js";
import * as Control_Semigroupoid from "../Control.Semigroupoid/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Library from "../Library/index.js";
import * as Override from "../Override/index.js";
import "../Record/index.js";
import * as Record_Builder from "../Record.Builder/index.js";
import * as Record_Unsafe_Union from "../Record.Unsafe.Union/index.js";
import { copyRecord as Record_Builder_copyRecord, unsafeInsert as Record_Builder_unsafeInsert, unsafeModify as Record_Builder_unsafeModify } from "../Record.Builder/foreign.js";
export function adjust(f) {
  return Record_Builder.build(Library.adjust(f));
}
export function direct(f) {
  return Library.handler(f)(Record_Builder_copyRecord({ x: 11 | 0 })).run(4 | 0);
}
export function detached(f) {
  const run = Library.handler(f)(Record_Builder_copyRecord({ x: 11 | 0 })).run;
  return run(4 | 0);
}
export function options(n) {
  return Record_Unsafe_Union.unsafeUnionFn(Record_Builder.buildFromScratch(Library.options(n)), {
    port: 80 | 0,
    secure: true
  });
}
export function literalTotal(n) {
  const r1 = Record_Builder_copyRecord({ x: n });
  const r = Record_Builder_unsafeInsert("y")(8 | 0)(r1);
  return r.x + r.y | 0;
}
export function sourceTotal(source) {
  const r1 = Record_Builder_copyRecord(source);
  const r = Record_Builder_unsafeInsert("y")(8 | 0)(r1);
  return r.x + r.y | 0;
}
export function reshape(n) {
  return Library.reshape(n)(Record_Builder_copyRecord({ x: 3 | 0 }));
}
export function reshapeUnknown(n) {
  return Record_Builder.build(Library.reshape(n));
}
export function overwrite(f) {
  return (g) => {
    return (/* @__PURE__ */ Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Library.adjust((composeArgument) => /* @__PURE__ */ f(/* @__PURE__ */ g(composeArgument))))(/* @__PURE__ */ Record_Builder.merge({})({})({ x: 9 | 0 })))(Record_Builder_copyRecord({ x: 4 | 0 }));
  };
}
export function overwriteTwice(f) {
  return (n) => {
    return Library.replace((composeArgument) => /* @__PURE__ */ f(/* @__PURE__ */ f(composeArgument)))(n);
  };
}
export function overwriteInput(f) {
  return (n) => {
    const x = /* @__PURE__ */ functorFunctionIntDictMap(f)(f)(n);
    return Library.replace(/* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn))(x);
  };
}
export function discardHooks(f) {
  return (n) => {
    const x = /* @__PURE__ */ functorFunctionIntDictMap(f)(f)(n);
    const hooks = [(q) => x + q | 0];
    return (port) => {
      const c = Library.config(hooks)(port);
      return {
        port: c.port + (1 | 0) | 0,
        count: 0 | 0
      };
    };
  };
}
export function discardRecursive(f) {
  return (n) => {
    const x = /* @__PURE__ */ functorFunctionIntDictMap(f)(f)(n);
    const hook$1 = ($int) => {
      let $argument0 = $int;
      while (true) {
        const $currentArgument0 = $argument0;
        if ($currentArgument0 === (0 | 0)) {
          return x;
        }
        const q = $currentArgument0;
        $argument0 = q - (1 | 0) | 0;
        continue;
      }
    };
    return (port) => {
      const c = Library.config([hook$1])(port);
      return {
        port: c.port + (1 | 0) | 0,
        count: 0 | 0
      };
    };
  };
}
export function discardGlobal(port) {
  const c = Library.config(initialHooks)(port);
  return {
    port: c.port + (1 | 0) | 0,
    count: 0 | 0
  };
}
export function hook(q) {
  return initial + q | 0;
}
export function discardNamed(port) {
  return Library.config([hook])(port).port;
}
export function discardImported(port) {
  return Library.configured(port).port;
}
export function runHook(dictionary) {
  return dictionary.runHook;
}
export function discardMethod(port) {
  return Library.config([/* @__PURE__ */ runHook(hookInt)])(port).port;
}
export function defaultValue(dictionary) {
  return dictionary.defaultValue;
}
export function discardDefault(port) {
  return Library.config([(q) => q + /* @__PURE__ */ defaultValue(defaultInt) | 0])(port).port;
}
export function beside(f) {
  return (make) => {
    return (n) => {
      const r = {
        run: make(n),
        x: f(n)
      };
      return r.run(3 | 0) + Library.adjust(f)(Record_Builder_copyRecord({ x: n })).x | 0;
    };
  };
}
export function ordered(make) {
  return (source) => {
    const $function = Control_Semigroupoid.compose(Record_Builder.semigroupoidBuilder);
    const f = make(1 | 0);
    const $result = (r1) => Record_Builder_unsafeModify("y")(f)(r1);
    return (/* @__PURE__ */ $function($result)(Library.adjust(make(2 | 0))))(Record_Builder_copyRecord(source(3 | 0)));
  };
}
const functorFunctionIntDictMap = /* @__PURE__ */ Data_Functor.map(Data_Functor.functorFn);
export const capture = Record_Builder.build(Library.adjust((x) => ($unit) => x));
export const overridden = Override.options;
export const initial = /* @__PURE__ */ functorFunctionIntDictMap((section585) => section585 + (1 | 0) | 0)((section593) => section593 * (3 | 0) | 0)(5 | 0);
export const initialHooks = [(q) => initial + q | 0];
export const hookInt = { runHook: (q) => initial + q | 0 };
export const defaultInt = { defaultValue: /* @__PURE__ */ functorFunctionIntDictMap((section767) => section767 + (1 | 0) | 0)((section775) => section775 * (3 | 0) | 0)(7 | 0) };
