export function sharedFunction(offset) {
  return (value) => value + offset | 0;
}
