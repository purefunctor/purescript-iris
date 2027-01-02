import * as Data_Show from "../Data.Show/index.js";
export function open(showADict) {
  return (value) => {
    const pair = (showBDict) => {
      return (showCDict) => {
        return (b) => (c) => Data_Show.show(showBDict)(b) + (Data_Show.show(showCDict)(c) + Data_Show.show(showBDict)(b));
      };
    };
    return pair(Data_Show.showArray(showADict))(Data_Show.showBoolean)([value])(true);
  };
}
export const closed = (() => {
  const pair = (showADict) => {
    return (showBDict) => {
      return (a) => (b) => Data_Show.show(showADict)(a) + Data_Show.show(showBDict)(b);
    };
  };
  return pair(Data_Show.showInt)(/* @__PURE__ */ Data_Show.showArray(Data_Show.showBoolean))(1 | 0)([true]);
})();
