import * as Data_Show from "../Data.Show/index.js";
export const once = /* @__PURE__ */ Data_Show.show(Data_Show.showInt)(1 | 0);
export const twice = /* @__PURE__ */ (() => {
  const render = (showADict) => {
    return /* @__PURE__ */ Data_Show.show(showADict);
  };
  return /* @__PURE__ */ render(Data_Show.showInt)(1 | 0) + /* @__PURE__ */ render(Data_Show.showBoolean)(true);
})();
export const explicit = ((value) => value + (1 | 0) | 0)(2 | 0);
