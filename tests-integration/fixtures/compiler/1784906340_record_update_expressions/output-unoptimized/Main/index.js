export function identity(value) {
  return value;
}
export const record = {
  first: 1 | 0,
  nested: { value: 2 | 0 },
  transform: identity
};
export const leaf = (() => {
  return {
    ...record,
    first: 2 | 0
  };
})();
export const typeChanging = (() => {
  return {
    ...record,
    first: "two"
  };
})();
export const multiple = (() => {
  return {
    ...record,
    first: 2 | 0,
    transform: identity
  };
})();
export const nested = (() => {
  return {
    ...record,
    nested: {
      ...record.nested,
      value: 3 | 0
    }
  };
})();
export const accessValue = (() => {
  return {
    ...record,
    first: record.nested.value
  };
})();
export const applicationBase = (() => {
  return {
    ...identity(record),
    first: 2 | 0
  };
})();
export const argument = (() => {
  return identity({
    ...record,
    first: 2 | 0
  });
})();
