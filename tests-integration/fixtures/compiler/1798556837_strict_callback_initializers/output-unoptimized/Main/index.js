import * as $runtime from "../runtime.js";
import * as Data_Function_Uncurried from "../Data.Function.Uncurried/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function initialize(force) {
  return (r) => {
    let $lazy_read;
    let $lazy_result;
    $lazy_read = $runtime.binding("read", () => {
      return ($unit) => {
        const unused = $lazy_result();
        const $result = Data_Function_Uncurried.runFn2(r.call);
        return $result(5 | 0)(2 | 0);
      };
    });
    $lazy_result = $runtime.binding("result", () => {
      return force(($unit$1) => $lazy_read()(Data_Unit.unit));
    });
    const read = $lazy_read();
    const result = $lazy_result();
    return result;
  };
}
export function unwrap(r) {
  return r;
}
export function invoke(semiringIntDict) {
  return (handler) => {
    const $function = (k) => k;
    const unused = Data_Semiring.add(semiringIntDict);
    const $result = unwrap(handler).call;
    return $function($result)(5 | 0)(2 | 0);
  };
}
