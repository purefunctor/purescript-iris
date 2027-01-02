import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Scan from "../Scan/index.js";
export function search(f) {
  return (limit) => {
    return Scan.scan(Data_Ord.lessThan(Data_Ord.ordInt))(f)(limit)(0 | 0);
  };
}
export function section(f) {
  return semiringIntDictAdd(f(3 | 0));
}
export function compareFrom(f) {
  return Data_Ord.greaterThan(Data_Ord.ordNumber)(f(5 | 0));
}
const semiringIntDictAdd = /* @__PURE__ */ Data_Semiring.add(Data_Semiring.semiringInt);
export const offset = /* @__PURE__ */ semiringIntDictAdd(2147483647 | 0);
export const above = /* @__PURE__ */ Data_Ord.greaterThan(Data_Ord.ordNumber)(1);
export const different = /* @__PURE__ */ Data_Eq.notEq(Data_Eq.eqNumber)(1);
