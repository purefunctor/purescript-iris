export function consume(dictionary) {
  return dictionary.consume;
}
export function testGiven(givenADict) {
  return (a) => {
    const b = consume(givenADict)(a);
    const c = consume(givenADict)(a);
    return /* @__PURE__ */ consume(givenADict)(a);
  };
}
