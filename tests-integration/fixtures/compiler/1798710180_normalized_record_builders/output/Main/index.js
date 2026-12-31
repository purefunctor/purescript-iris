import "../Control.Category/index.js";
import "../Control.Semigroupoid/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Library from "../Library/index.js";
import * as Override from "../Override/index.js";
import "../Record/index.js";
import * as Record_Builder from "../Record.Builder/index.js";
import { copyRecord as Record_Builder_copyRecord } from "../Record.Builder/foreign.js";
export function adjust(f) {
  return (r1) => {
    const record = Record_Builder_copyRecord(r1);
    record.y = 7 | 0;
    record.x = f(record.x);
    return record;
  };
}
export function capture(r1) {
  const record = Record_Builder_copyRecord(r1);
  record.y = 7 | 0;
  const x = record.x;
  const $result = ($unit) => x;
  record.x = $result;
  return record;
}
export function direct(f) {
  return {
    x: 11 | 0,
    run: f
  }.run(4 | 0);
}
export function detached(f) {
  const run = {
    x: 11 | 0,
    run: f
  }.run;
  return run(4 | 0);
}
export function options(n) {
  return {
    port: n + (1 | 0) | 0,
    secure: true
  };
}
export function literalTotal(n) {
  const r = {
    x: n,
    y: 8 | 0
  };
  return r.x + r.y | 0;
}
export function sourceTotal(source) {
  const record = Record_Builder_copyRecord(source);
  record.y = 8 | 0;
  return record.x + record.y | 0;
}
export function reshape(n) {
  return { y: 3 | 0 };
}
export function reshapeUnknown(n) {
  return Record_Builder.build(Library.reshape(n));
}
export function overwrite(f) {
  return (g) => {
    const x = f(g(4 | 0));
    return {
      x: 9 | 0,
      y: 7 | 0
    };
  };
}
export function overwriteTwice(f) {
  return (n) => {
    const x = f(f(n));
    return { x: 9 | 0 };
  };
}
export function overwriteInput(f) {
  return (n) => {
    const x = functorFunctionIntDictMap(f)(f)(n);
    return { x: 9 | 0 };
  };
}
export function discardHooks(f) {
  return (n) => {
    const x = functorFunctionIntDictMap(f)(f)(n);
    const hooks = [(q) => x + q | 0];
    return (port) => {
      return {
        port: {
          port,
          hooks: []
        }.port + (1 | 0) | 0,
        count: 0 | 0
      };
    };
  };
}
export function discardRecursive(f) {
  return (n) => {
    const x = functorFunctionIntDictMap(f)(f)(n);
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
      return {
        port: {
          port,
          hooks: []
        }.port + (1 | 0) | 0,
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
      return {
        run: make(n),
        x: f(n)
      }.run(3 | 0) + {
        x: f(n),
        y: 7 | 0
      }.x | 0;
    };
  };
}
export function ordered(make) {
  return (source) => {
    const f = make(1 | 0);
    const f$1 = make(2 | 0);
    const record = Record_Builder_copyRecord(source(3 | 0));
    record.y = 7 | 0;
    record.x = f$1(record.x);
    record.y = f(record.y);
    return record;
  };
}
const functorFunctionIntDictMap = /* @__PURE__ */ Data_Functor.map(Data_Functor.functorFn);
export const overridden = Override.options;
export const initial = /* @__PURE__ */ functorFunctionIntDictMap((section585) => section585 + (1 | 0) | 0)((section593) => section593 * (3 | 0) | 0)(5 | 0);
export const initialHooks = [(q) => initial + q | 0];
export const hookInt = { runHook: (q) => initial + q | 0 };
export const defaultInt = { defaultValue: /* @__PURE__ */ functorFunctionIntDictMap((section767) => section767 + (1 | 0) | 0)((section775) => section775 * (3 | 0) | 0)(7 | 0) };
