let next = 0;

export const allocate = expected => {
  if (++next !== expected) throw new Error("unexpected allocation");
  return { index: next };
};
