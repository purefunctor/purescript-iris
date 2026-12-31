export function inspect(x) {
  return this === undefined ? x : -x;
}

export const privateInspect = inspect;
