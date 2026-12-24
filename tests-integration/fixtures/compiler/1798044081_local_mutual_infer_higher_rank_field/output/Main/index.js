export function outer(flag) {
  const use = (n) => {
    return make(n).run(1 | 0);
  };
  const make = (n$1) => {
    const ignored = use(n$1);
    return identities;
  };
  if (make(flag).run(true)) {
    return use(flag);
  } else {
    return 0 | 0;
  }
}
export const identities = { run: (value) => value };
