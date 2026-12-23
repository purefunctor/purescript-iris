import * as Data_Show from "../Data.Show/index.js";
export function identity(value) {
  return value;
}
export function casePattern(value) {
  if (value === (0 | 0)) {
    const $function = identity;
    return /* @__PURE__ */ showIntDictShow($function(1 | 0));
  }
  const $function$1 = identity;
  return $function$1("text");
}
export function equation($function) {
  return ($int) => {
    if ($int === (0 | 0)) {
      const $function$1 = $function;
      return /* @__PURE__ */ showIntDictShow($function$1(1 | 0));
    }
    const $function$2 = $function;
    return $function$2("text");
  };
}
const showIntDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
