export const calls = [];
export const observe = x => {
  calls.push(x);
  return x;
};
export const curried = x => f => y => f(x)(y);
export const pick = xs => f => i => f(xs[i]);
export const eager = x => {
  calls.push(x);
  return y => x + y;
};
