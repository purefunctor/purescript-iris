export function make(n) {
  const ignored = call(n);
  return identities;
}
export function call(n) {
  return make(n).run(1 | 0);
}
export const identities = { run: (value) => value };
export const text = make(1 | 0).run("text");
