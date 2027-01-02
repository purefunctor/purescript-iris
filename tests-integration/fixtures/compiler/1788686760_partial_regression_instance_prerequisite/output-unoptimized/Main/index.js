import * as $runtime from "../runtime.js";
export const Wrapped = ($value0) => ({
  tag: "Wrapped",
  _1: $value0
});
export function select(dictionary) {
  return dictionary.select;
}
export function selectWrapped(selectADict) {
  return { select: ($wrapped) => {
    if ($wrapped.tag === "Wrapped") {
      const { _1: first } = $wrapped;
      return ($wrapped$1) => {
        if ($wrapped$1.tag === "Wrapped") {
          return {
            tag: "Wrapped",
            _1: select(selectADict)(first)($wrapped$1._1)
          };
        } else {
          throw $runtime.patternFailure();
        }
      };
    } else {
      throw $runtime.patternFailure();
    }
  } };
}
export const selectInt = { select: (first) => (second) => second };
export const ordinaryPrerequisite = select(/* @__PURE__ */ selectWrapped(selectInt))({
  tag: "Wrapped",
  _1: 10 | 0
})({
  tag: "Wrapped",
  _1: 20 | 0
});
