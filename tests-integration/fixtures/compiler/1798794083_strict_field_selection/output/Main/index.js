import "../Data.Tuple/index.js";
export function view(input) {
  return input.value;
}
export function first(read) {
  const field = read(5 | 0);
  const field$1 = read(9 | 0);
  return field;
}
export function partial(read) {
  const field = read(1 | 0);
  const field$1 = read(6 | 0);
  return (b) => field + b | 0;
}
export function combine(read) {
  const left = read(2 | 0);
  const right = read(8 | 0);
  return (right - left | 0) + right | 0;
}
export function select(read) {
  return {
    value: read(7 | 0),
    config: { limit: 4 | 0 }
  };
}
export function invoke(make) {
  const pair = {
    run: make(2 | 0),
    bias: 4 | 0
  };
  return pair.run(3 | 0);
}
