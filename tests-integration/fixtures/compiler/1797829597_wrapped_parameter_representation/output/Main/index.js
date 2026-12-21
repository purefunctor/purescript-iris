export function twice(next) {
  return (years) => {
    const result = next(years);
    return [result, result];
  };
}
