export const startTimer = (milliseconds) => (effect) => () => {
  const timer = setTimeout(effect, milliseconds);
  return () => clearTimeout(timer);
};
