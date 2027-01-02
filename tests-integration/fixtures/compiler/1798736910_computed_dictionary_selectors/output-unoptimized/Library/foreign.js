export const calls = [];
export const observe = n => {
  calls.push(n);
  return n;
};
