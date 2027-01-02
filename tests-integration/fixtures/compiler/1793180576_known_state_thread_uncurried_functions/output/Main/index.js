export function addToReference(reference, amount) {
  const section59 = reference.value;
  const $value = section59 + amount | 0;
  return reference.value = $value;
}
export function addTwice(value) {
  const reference = { value };
  addToReference(reference, 2 | 0);
  return addToReference(reference, 3 | 0);
}
