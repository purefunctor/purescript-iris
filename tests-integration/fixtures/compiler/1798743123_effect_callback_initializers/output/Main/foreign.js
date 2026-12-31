export const calls = [];
export const prepare = value => {
  calls.push(value);
  return (a, b) => a + b + value;
};
export const run = callback => {
  calls.push("run");
  return callback(8, 2);
};
