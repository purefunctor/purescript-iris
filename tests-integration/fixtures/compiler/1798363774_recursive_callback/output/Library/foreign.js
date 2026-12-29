export const calls = [];
export const observe = seed => {
  calls.push(seed);
  if (seed < 0) throw new Error("negative seed");
  return seed;
};
