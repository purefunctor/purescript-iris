export const Proxy = "Proxy";
export function grouped(dictionary) {
  return dictionary.grouped;
}
export const grouped1 = /* @__PURE__ */ (() => {
  return { grouped: (value) => {
    return ($proxy) => {
      const local = (localValue) => {
        return ($proxy$1) => {
          return localValue;
        };
      };
      return local(value)("Proxy");
    };
  } };
})();
