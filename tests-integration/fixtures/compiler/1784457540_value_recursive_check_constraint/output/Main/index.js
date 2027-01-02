export function append(dictionary) {
  return dictionary.append;
}
export function test(semigroupADict) {
  return (value) => semigroupADict.append(value)(test(semigroupADict)(value));
}
