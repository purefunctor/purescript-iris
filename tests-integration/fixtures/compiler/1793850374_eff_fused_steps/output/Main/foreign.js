export const recorded = [];
export const completed = [];

export const record = (value) => () => {
  recorded.push(value);
  return value * 2;
};
export const later = (callback) => () => queueMicrotask(() => callback(17)());
export const complete = (value) => () => {
  completed.push(value);
};
