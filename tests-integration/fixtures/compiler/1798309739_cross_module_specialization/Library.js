export const calls = [];
export const observe = n => {
  calls.push(n);
  if (n < 0) throw new Error("negative");
  return n;
};
