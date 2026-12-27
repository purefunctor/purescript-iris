export const calls = [];
export const observe = n => {
  calls.push(n);
  return n;
};
export const collect = x => y => z => [x, y, z];
