import * as Data_Show from "../Data.Show/index.js";
export const once = (() => {
  const render = (showADict) => {
    return Data_Show.show(showADict);
  };
  return render(Data_Show.showInt)(1 | 0);
})();
export const twice = (() => {
  const render = (showADict) => {
    return Data_Show.show(showADict);
  };
  return render(Data_Show.showInt)(1 | 0) + render(Data_Show.showBoolean)(true);
})();
export const explicit = ((value) => value + (1 | 0) | 0)(2 | 0);
