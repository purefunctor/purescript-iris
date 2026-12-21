export const emptyBuffer = [];

export const push = function (value) {
  return function (buffer) {
    return buffer.concat([value]);
  };
};

export const total = function (buffer) {
  return buffer.reduce(function (sum, value) {
    return sum + value;
  }, 0);
};

export const pushLabelled = function (label) {
  return function (buffer) {
    return buffer.concat([label.length]);
  };
};
