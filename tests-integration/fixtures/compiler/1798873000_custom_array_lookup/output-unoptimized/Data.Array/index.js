export function head(xs) {
  if (Array.isArray(xs) && xs.length === 2) {
    const y = xs[1];
    return {
      tag: "Just",
      _1: y
    };
  }
  return "Nothing";
}
