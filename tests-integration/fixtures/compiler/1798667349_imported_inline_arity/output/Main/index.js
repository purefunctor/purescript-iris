import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function eager(f) {
  return Data_Maybe.maybe(f(Data_Unit.unit))(/* @__PURE__ */ semiringIntDictAdd(1 | 0));
}
export function partial(f) {
  return Data_Maybe["maybe'"](f)(/* @__PURE__ */ semiringIntDictAdd(1 | 0));
}
export function saturated(f) {
  return (m) => {
    return Data_Maybe["maybe'"](f)(/* @__PURE__ */ semiringIntDictAdd(1 | 0))(m);
  };
}
const semiringIntDictAdd = /* @__PURE__ */ Data_Semiring.add(Data_Semiring.semiringInt);
