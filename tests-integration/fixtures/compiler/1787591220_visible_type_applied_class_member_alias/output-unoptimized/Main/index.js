export function name(dictionary) {
  return dictionary.name;
}
export function use(namedBodyDict) {
  return ($body) => {
    const alias = name;
    return alias(namedBodyDict);
  };
}
