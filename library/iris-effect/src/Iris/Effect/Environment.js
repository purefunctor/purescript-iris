export const none = {};

export const insertKey = (key) => (service) => (environment) => ({ ...environment, [key]: service });

export const unionUnsafe = (left) => (right) => ({ ...left, ...right });
