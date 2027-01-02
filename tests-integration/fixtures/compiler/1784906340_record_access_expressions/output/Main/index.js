export function identity(value) {
  return value;
}
export const record = {
  function: identity,
  nested: { value: 42 | 0 }
};
export const direct = record.nested;
export const chained = 42 | 0;
export const functionPosition = 1 | 0;
export const argument = identity(record.nested);
export const applicationBase = 42 | 0;
