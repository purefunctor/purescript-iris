import * as Data_Functor from "../Data.Functor/index.js";
export function ignore(functorFDict) {
  return (action) => /* @__PURE__ */ Data_Functor.void(functorFDict)(action);
}
