export function inspect(x) {
  return this === undefined ? x : -x;
}

export function difference(x, y) {
  return this === undefined ? x - y : y - x;
}

export const offset = n => function (x) {
  return this === undefined ? n + x : -x;
};

export const limit = Math.max(3, 4);
