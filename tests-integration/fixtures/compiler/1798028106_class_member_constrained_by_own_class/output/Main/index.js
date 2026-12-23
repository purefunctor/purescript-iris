export const Proxy = "Proxy";
export function same(dictionary) {
  return dictionary.same;
}
export function other(dictionary) {
  return dictionary.other;
}
export function useSame(sameADict) {
  return (proxy) => /* @__PURE__ */ same(sameADict)(sameADict)(proxy);
}
export function useOther(otherADict) {
  return (proxy) => /* @__PURE__ */ other(otherADict)(otherADict)(proxy);
}
