export const newRef = value => ({ value });
export const exchange = cell => next => { cell.value = next; return next; };
