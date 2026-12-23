export function consume(f) {
  let $argument0 = f;
  while (true) {
    const $currentArgument0 = $argument0;
    $argument0 = $currentArgument0;
    continue;
  }
}
export function polymorphic(f) {
  return f(0 | 0);
}
export const leak = consume(polymorphic);
