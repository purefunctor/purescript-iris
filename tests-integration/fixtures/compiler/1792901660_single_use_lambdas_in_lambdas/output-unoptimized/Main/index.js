export function sharedFunction(offset) {
  const shift = (value) => {
    return value + offset | 0;
  };
  return (value$1) => shift(value$1);
}
