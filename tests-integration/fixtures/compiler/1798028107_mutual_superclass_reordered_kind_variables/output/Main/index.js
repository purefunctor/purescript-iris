export const Proxy = "Proxy";
export const D = ($value0) => ({
  tag: "D",
  _1: $value0
});
export const Stop = "Stop";
function $super(dictionary) {
  return dictionary.super;
}
export function sub(dictionary) {
  return dictionary.sub;
}
export function useSuper(subFADict) {
  return (proxy) => /* @__PURE__ */ $super(/* @__PURE__ */ subFADict.Super0())(proxy);
}
export const superTypeTypeIntArray = { super: ($proxy) => "Stop" };
export const subTypeTypeArrayInt = {
  Super0: () => superTypeTypeIntArray,
  sub: ($proxy) => 1 | 0
};
export const useInstance = /* @__PURE__ */ useSuper(subTypeTypeArrayInt)("Proxy");
export { $super as "super" };
