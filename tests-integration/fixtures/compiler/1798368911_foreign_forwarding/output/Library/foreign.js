export const calls = [];
export const observe = n => {
  calls.push(n);
  return n;
};
export const forward = f => x => y => f(x, y);
export let implementation = n => n + 1;
export const replace = () => { implementation = n => n + 100; };
