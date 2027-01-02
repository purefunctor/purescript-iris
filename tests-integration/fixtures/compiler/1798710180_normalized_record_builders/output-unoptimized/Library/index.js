import * as Control_Semigroupoid from "../Control.Semigroupoid/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Record_Builder from "../Record.Builder/index.js";
export function adjust(f) {
  return Control_Semigroupoid.compose(Record_Builder.semigroupoidBuilder)(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "x" })("Proxy")(f))(Record_Builder.insert({})({})({ reflectSymbol: ($proxy) => "y" })("Proxy")(7 | 0));
}
export function overwrite(f) {
  return Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "x" })("Proxy")(f))(Record_Builder.merge({})({})({ x: 9 | 0 }));
}
export function replace(f) {
  return (n) => {
    return Record_Builder.build(overwrite(f))({ x: n });
  };
}
export function handler(f) {
  return Record_Builder.insert({})({})({ reflectSymbol: ($proxy) => "run" })("Proxy")(f);
}
export function resetHooks(hooks) {
  return Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.insert({})({})({ reflectSymbol: ($proxy) => "hooks" })("Proxy")(hooks))(Record_Builder.merge({})({})({ hooks: [] }));
}
export function config(hooks) {
  return (port) => {
    return Record_Builder.build(resetHooks(hooks))({ port });
  };
}
export function configured(port) {
  return config([(q) => initial + q | 0])(port);
}
export function withY(n) {
  return Record_Builder.insert({})({})({ reflectSymbol: ($proxy) => "y" })("Proxy")(n);
}
export function options(n) {
  return Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.insert({})({})({ reflectSymbol: ($proxy) => "port" })("Proxy")(n))(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "port" })("Proxy")((section393) => section393 + (1 | 0) | 0));
}
export function reshape(value) {
  return Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.insert({})({})({ reflectSymbol: ($proxy) => "unused" })("Proxy")(value))(Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.rename({ reflectSymbol: ($proxy) => "x" })({ reflectSymbol: ($proxy) => "y" })({})({})({})({})("Proxy")("Proxy"))(Record_Builder.delete({ reflectSymbol: ($proxy) => "unused" })({})({})("Proxy")));
}
export const initial = Data_Functor.map(Data_Functor.functorFn)((section270) => section270 + (1 | 0) | 0)((section278) => /* @__PURE__ */ Math.imul(section278, 3 | 0))(5 | 0);
export const y = "Proxy";
