import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Library from "../Library/index.js";
export function factory(n) {
  return {
    run: (x) => n + x | 0,
    value: Library.observe(n)
  };
}
export function render(showADict) {
  return (value) => "week: " + Data_Show.show(showADict)(value);
}
export const partial = /* @__PURE__ */ Library.pair(3 | 0);
export const foreignPartial = /* @__PURE__ */ Library.collect(4 | 0)(5 | 0);
export const strict = Library.collect(Library.observe(7 | 0))(8 | 0);
export const saturated = Library.observe(9 | 0);
export const mapped = Data_Functor.map(Data_Functor.functorFn)(Library.observe)(Library.observe)(11 | 0);
export const shared = (() => {
  const x = Library.observe(13 | 0);
  return x + x | 0;
})();
export const sharedPair = /* @__PURE__ */ (() => {
  const f = /* @__PURE__ */ Library.pair(17 | 0);
  return {
    a: f,
    b: f
  };
})();
export const strictFields = factory(19 | 0);
export const describe = /* @__PURE__ */ render(/* @__PURE__ */ Data_Show.showRecord({})({})(/* @__PURE__ */ Data_Show.showRecordFieldsCons({ reflectSymbol: ($proxy) => "fri" })(/* @__PURE__ */ Data_Show.showRecordFieldsCons({ reflectSymbol: ($proxy) => "mon" })(/* @__PURE__ */ Data_Show.showRecordFieldsCons({ reflectSymbol: ($proxy) => "sat" })(/* @__PURE__ */ Data_Show.showRecordFieldsCons({ reflectSymbol: ($proxy) => "sun" })(/* @__PURE__ */ Data_Show.showRecordFieldsCons({ reflectSymbol: ($proxy) => "thu" })(/* @__PURE__ */ Data_Show.showRecordFieldsCons({ reflectSymbol: ($proxy) => "tue" })(/* @__PURE__ */ Data_Show.showRecordFieldsConsNil({ reflectSymbol: ($proxy) => "wed" })(Data_Show.showInt))(Data_Show.showInt))(Data_Show.showInt))(Data_Show.showInt))(Data_Show.showInt))(Data_Show.showInt))(Data_Show.showInt)));
