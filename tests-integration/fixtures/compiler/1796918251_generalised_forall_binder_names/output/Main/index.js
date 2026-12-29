import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Helper from "../Helper/index.js";
export function mapShow(functorFDict) {
  return (showADict) => {
    return /* @__PURE__ */ Data_Functor.map(functorFDict)(/* @__PURE__ */ Data_Show.show(showADict));
  };
}
export function unwrapWithDefault(value) {
  return value;
}
export function twoDefaults(first) {
  return (second) => {
    return {
      first,
      second
    };
  };
}
export function applyDefault($function) {
  return (value) => {
    return $function(value);
  };
}
export function localIdentity(value) {
  return value;
}
export function applyScoped(f) {
  return f(0 | 0);
}
export function scopedNothing($s) {
  return "Nothing";
}
export const aliasFromMaybe = Data_Maybe.fromMaybe;
export const chainedFromMaybe = Helper.reexportedFromMaybe;
export const promoted = "Nothing";
