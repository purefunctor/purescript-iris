export const freshEffect = (() => {
  const $value = () => {
    return 1 | 0;
  };
  return () => {
    return { value: $value };
  };
})();
export const freshFunction = (() => {
  const $value = (x) => x + (1 | 0) | 0;
  return () => {
    return { value: $value };
  };
})();
