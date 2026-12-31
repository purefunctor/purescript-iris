import * as Data_Functor from "../Data.Functor/index.js";
import * as Library from "../Library/index.js";
export const partial = /* @__PURE__ */ Library.pair(3 | 0);
export const foreignPartial = /* @__PURE__ */ Library.collect(4 | 0)(5 | 0);
export const strict = Library.collect(Library.observe(7 | 0))(8 | 0);
export const saturated = Library.observe(9 | 0);
export const mapped = Data_Functor.map(Data_Functor.functorFn)(Library.observe)(Library.observe)(11 | 0);
export const shared = (() => {
  const x = Library.observe(13 | 0);
  return x + x | 0;
})();
