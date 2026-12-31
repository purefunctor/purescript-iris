import * as Data_Functor from "../Data.Functor/index.js";
export function capture(f) {
  return (n) => {
    const x = /* @__PURE__ */ Data_Functor.map(Data_Functor.functorFn)(f)(f)(n);
    const $value = ($argument0) => x;
    return () => {
      return n;
    };
  };
}
