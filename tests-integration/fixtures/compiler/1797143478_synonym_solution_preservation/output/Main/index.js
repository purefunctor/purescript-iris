export function combine(x) {
  return ($record) => {
    return x;
  };
}
export function result(x) {
  return combine(x)(x);
}
