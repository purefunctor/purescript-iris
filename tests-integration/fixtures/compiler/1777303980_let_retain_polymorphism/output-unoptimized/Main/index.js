export const Tuple = ($value0) => ($value1) => ({
  tag: "Tuple",
  _1: $value0,
  _2: $value1
});
export function append(dictionary) {
  return dictionary.append;
}
export function test(semigroupADict) {
  return (semigroupBDict) => {
    return (a1) => {
      return (a2) => {
        return (b1) => {
          return (b2) => {
            const appendLocal = append;
            return {
              tag: "Tuple",
              _1: appendLocal(semigroupADict)(a1)(a2),
              _2: appendLocal(semigroupBDict)(b1)(b2)
            };
          };
        };
      };
    };
  };
}
