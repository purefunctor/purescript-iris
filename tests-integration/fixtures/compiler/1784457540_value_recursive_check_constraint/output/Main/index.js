export function append(dictionary) {
  return dictionary.append;
}
export function test(semigroupADict) {
  return (value) => {
    const append$1 = semigroupADict.append;
    return append$1(value)(test(semigroupADict)(value));
  };
}
