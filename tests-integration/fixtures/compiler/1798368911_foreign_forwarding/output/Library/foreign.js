export const calls = [];
export const observe = n => {
  calls.push(n);
  return n;
};
export const forward = f => x => y => f(x, y);
