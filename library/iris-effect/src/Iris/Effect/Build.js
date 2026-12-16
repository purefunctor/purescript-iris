export const newCache = () => new WeakMap();
export const newKey = () => ({});

export const lookup = cache => key => found => missing => () =>
  cache.has(key) ? found(cache.get(key)) : missing;

export const remember = cache => key => value => () => {
  cache.set(key, value);
};
