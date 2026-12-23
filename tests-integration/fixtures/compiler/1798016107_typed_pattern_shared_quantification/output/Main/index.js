import * as Data_Show from "../Data.Show/index.js";
export function showFirst(showADict) {
  return (value) => ($b) => /* @__PURE__ */ Data_Show.show(showADict)(value);
}
export function wildcard(value) {
  if (value === (0 | 0)) {
    return 1 | 0;
  }
  return 2 | 0;
}
export function fallback(value) {
  const $scrutinee = /* @__PURE__ */ showFirst(Data_Show.showInt);
  if (value === (0 | 0)) {
    const $function = $scrutinee;
    return $function(1 | 0)(true);
  }
  return "fallback";
}
export function equation($maybe) {
  return ($int) => {
    if ($int === (0 | 0)) {
      return 1 | 0;
    }
    return 2 | 0;
  };
}
export function namedEquation($maybe) {
  return ($int) => {
    if ($int === (0 | 0)) {
      const named = $maybe;
      return 1 | 0;
    }
    return 2 | 0;
  };
}
export function laterColumn($int) {
  return ($maybe) => {
    if ($int === (0 | 0)) {
      return 1 | 0;
    }
    return 2 | 0;
  };
}
export function polymorphicSibling($array) {
  return ($int) => {
    if ($int === (0 | 0)) {
      const values = $array;
      return values;
    }
    const values$1 = $array;
    return values$1;
  };
}
export const emptyArray = /* @__PURE__ */ (() => {
  const $scrutinee = [];
  const values = $scrutinee;
  return values;
})();
export const equations = [equation("Nothing")(0 | 0), equation("Nothing")(1 | 0)];
export const letPattern = /* @__PURE__ */ (() => {
  const $scrutinee = [];
  const values = $scrutinee;
  return values;
})();
export const namedEquations = [namedEquation("Nothing")(0 | 0), namedEquation("Nothing")(1 | 0)];
export const laterColumns = [laterColumn(0 | 0)("Nothing"), laterColumn(1 | 0)("Nothing")];
export const polymorphicSiblings = [polymorphicSibling([])(0 | 0), polymorphicSibling([])(1 | 0)];
