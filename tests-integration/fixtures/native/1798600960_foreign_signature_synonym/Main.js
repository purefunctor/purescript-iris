export const addSynonym = function (x) {
  return function (y) {
    return x + y;
  };
};

export const showWith = function (dictionary) {
  return function (value) {
    return "dictionary";
  };
};
