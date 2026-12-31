export const calls = [];
export const observe = value => {
  calls.push(value);
  return value;
};
