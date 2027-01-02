export function consume(dictionary) {
  return dictionary.consume;
}
export function testGiven(givenADict) {
  return (a) => {
    const b = givenADict.consume(a);
    const c = givenADict.consume(a);
    return givenADict.consume(a);
  };
}
