export const Box = "Box";
export function keep(x) {
  return ($record) => {
    return x;
  };
}
export function result(x) {
  return keep(x)(x);
}
