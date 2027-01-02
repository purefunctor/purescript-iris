export function append(dictionary) {
  return dictionary.append;
}
export function test(semigroupADict) {
  return (value) => append(semigroupADict)(value)(test(semigroupADict)(value));
}
