import * as Control_Category from "../Control.Category/index.js";
import * as Control_Semigroupoid from "../Control.Semigroupoid/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Library from "../Library/index.js";
import * as Override from "../Override/index.js";
import * as Record from "../Record/index.js";
import * as Record_Builder from "../Record.Builder/index.js";
export function adjust(f) {
  return Record_Builder.build(Library.adjust(f));
}
export function direct(f) {
  return Record_Builder.build(Library.handler(f))({ x: 11 | 0 }).run(4 | 0);
}
export function detached(f) {
  const run = Record_Builder.build(Library.handler(f))({ x: 11 | 0 }).run;
  return run(4 | 0);
}
export function options(n) {
  return Record.merge({})({})(Record_Builder.buildFromScratch(Library.options(n)))({
    port: 80 | 0,
    secure: true
  });
}
export function literalTotal(n) {
  return Override.withLiteral((r) => r.x + r.y | 0)(n);
}
export function sourceTotal(source) {
  return Override.withSource((r) => r.x + r.y | 0)(source);
}
export function reshape(n) {
  return Record_Builder.build(Library.reshape(n))({ x: 3 | 0 });
}
export function reshapeUnknown(n) {
  return Record_Builder.build(Library.reshape(n));
}
export function overwrite(f) {
  return (g) => {
    return Record_Builder.build(Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Library.adjust((composeArgument) => f(g(composeArgument))))(Record_Builder.merge({})({})({ x: 9 | 0 })))({ x: 4 | 0 });
  };
}
export function overwriteTwice(f) {
  return (n) => {
    return Library.replace((composeArgument) => f(f(composeArgument)))(n);
  };
}
export function overwriteInput(f) {
  return (n) => {
    const x = functorFunctionIntDictMap(f)(f)(n);
    return Library.replace(Control_Category.identity(Control_Category.categoryFn))(x);
  };
}
export function discardHooks(f) {
  return (n) => {
    const x = functorFunctionIntDictMap(f)(f)(n);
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
  return Library.config([runHook(hookInt)])(port).port;
}
export function defaultValue(dictionary) {
  return dictionary.defaultValue;
}
export function discardDefault(port) {
  return Library.config([(q) => q + defaultValue(defaultInt) | 0])(port).port;
}
export function beside(f) {
  return (make) => {
    return (n) => {
      const r = {
        run: make(n),
        x: f(n)
      };
      return r.run(3 | 0) + Record_Builder.build(Library.adjust(f))({ x: n }).x | 0;
    };
  };
}
export function ordered(make) {
  return (source) => {
    return Record_Builder.build(Control_Semigroupoid.compose(Record_Builder.semigroupoidBuilder)(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "y" })(Library.y)(make(1 | 0)))(Library.adjust(make(2 | 0))))(source(3 | 0));
  };
}
const functorFunctionIntDictMap = /* @__PURE__ */ Data_Functor.map(Data_Functor.functorFn);
export const capture = Record_Builder.build(Library.adjust((x) => ($unit) => x));
export const overridden = Override.options;
export const initial = functorFunctionIntDictMap((section585) => section585 + (1 | 0) | 0)((section593) => /* @__PURE__ */ Math.imul(section593, 3 | 0))(5 | 0);
export const initialHooks = [(q) => initial + q | 0];
export const hookInt = { runHook: (q) => initial + q | 0 };
export const defaultInt = { defaultValue: functorFunctionIntDictMap((section767) => section767 + (1 | 0) | 0)((section775) => /* @__PURE__ */ Math.imul(section775, 3 | 0))(7 | 0) };
