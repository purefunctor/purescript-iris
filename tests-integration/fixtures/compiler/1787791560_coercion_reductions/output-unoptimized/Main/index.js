import * as $runtime from "../runtime.js";
import * as Lookalike from "../Lookalike/index.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Empty = "Empty";
export const unsafelyCoerced = 42 | 0;
export const safelyCoerced = 42 | 0;
export const lookalikeUnsafeCoerce = /* @__PURE__ */ Lookalike.unsafeCoerce(42 | 0);
export const lookalikeSafeCoerce = /* @__PURE__ */ Lookalike.coerce(42 | 0);
export const coercedChar = Lookalike.matches("a");
export const coercedRecord = (() => {
  const $scrutinee = { values: [1] };
  if (Array.isArray($scrutinee.values) && $scrutinee.values.length === 1 && $scrutinee.values[0] === (1 | 0)) {
    return true;
  }
  return false;
})();
export const coercedBox = (() => {
  const $scrutinee = {
    tag: "Box",
    _1: 21 | 0
  };
  if ($scrutinee.tag === "Box") {
    return $scrutinee._1;
  }
  if ($scrutinee === "Empty") {
    return 0 | 0;
  }
  throw $runtime.patternFailure();
})();
