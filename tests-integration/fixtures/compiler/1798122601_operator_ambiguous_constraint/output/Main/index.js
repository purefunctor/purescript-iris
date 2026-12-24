export function name(dictionary) {
  return dictionary.name;
}
export function useNamed(named) {
  return ($int) => {
    return /* @__PURE__ */ named(nameInt);
  };
}
export function makeNamed($int) {
  return ($int$1) => {
    return (nameADict) => "named";
  };
}
export function apply($function) {
  return (value) => {
    return $function(value);
  };
}
export const nameInt = { name: "int" };
export const direct = useNamed((nameADict) => /* @__PURE__ */ makeNamed(1 | 0)(2 | 0)(nameADict))(1 | 0);
export const inferred = (($function) => useNamed(apply($function)(1 | 0))(2 | 0))(makeNamed(1 | 0));
