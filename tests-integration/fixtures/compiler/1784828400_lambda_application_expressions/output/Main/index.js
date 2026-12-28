export function apply($function) {
  return (value) => {
    return $function(value);
  };
}
export function argument(value) {
  return value;
}
export const functionPosition = apply;
