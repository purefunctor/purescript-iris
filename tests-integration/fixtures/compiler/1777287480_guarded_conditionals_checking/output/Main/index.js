export function singleton(dictionary) {
  return dictionary.singleton;
}
export function produce(dictionary) {
  return dictionary.produce;
}
export function identity(x) {
  return x;
}
export function test(buildFDict) {
  return (section62) => {
    return (section63) => {
      const from = section62;
      const to = section63;
      if (from) {
        return singleton(buildFDict)(true);
      } else {
        if (to) {
          return produce(buildFDict)(identity)(true);
        } else {
          return produce(buildFDict)(identity)(false);
        }
      }
    };
  };
}
