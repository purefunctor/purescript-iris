export const calls = [];
export const observe = n => {
  calls.push(n);
  return n;
};
var collectImpl = x => y => z => [x, y, z];
export const collect = collectImpl;
collectImpl = observe;
