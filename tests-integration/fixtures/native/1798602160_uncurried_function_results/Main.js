export const makeScaler = function (factor) {
  return function (value) {
    return factor * value;
  };
};

export const makeOffset = function (left, right) {
  return function (value) {
    return left + right + value;
  };
};
