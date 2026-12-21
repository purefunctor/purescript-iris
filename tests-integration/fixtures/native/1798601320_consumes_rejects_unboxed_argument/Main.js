export const scale = function (count) {
  return function (text) {
    return text.repeat(count);
  };
};
