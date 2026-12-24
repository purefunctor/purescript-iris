export const Tuple = ($value0) => ($value1) => ({
  tag: "Tuple",
  _1: $value0,
  _2: $value1
});
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Chained = ($value0) => ($value1) => ({
  tag: "Chained",
  _1: $value0,
  _2: $value1
});
export function known(dictionary) {
  return dictionary.known;
}
export function pair(dictionary) {
  return dictionary.pair;
}
export function describe(dictionary) {
  return dictionary.describe;
}
export function describeTuple(describeADict) {
  return (describeBDict) => {
    return { describe: ($tuple) => {
      if ($tuple.tag === "Tuple") {
        const { _1: first } = $tuple;
        return /* @__PURE__ */ describe(describeADict)(first);
      } else {
        throw new Error("Pattern match failure");
      }
    } };
  };
}
export function keep(value) {
  return ($b) => {
    return value;
  };
}
export function same(value) {
  return ($a) => {
    return value;
  };
}
export function waitsLast(first) {
  return (second) => {
    return keep(/* @__PURE__ */ describeTupleIntIntDictDescribe(/* @__PURE__ */ pairIntIntTupleIntDictPair(first)(second)))(middle(first)(second));
  };
}
export function middle(first) {
  return (second) => {
    return keep(same(second)(/* @__PURE__ */ knownIntIntDictKnown(first)))(determines(first)(second));
  };
}
export function determines(first) {
  return (second) => {
    return keep(same(first)(/* @__PURE__ */ knownIntIntDictKnown(0 | 0)))(waitsLast(first)(second));
  };
}
export function alphaWaits(first) {
  return (second) => {
    return keep(/* @__PURE__ */ describeTupleIntIntDictDescribe(/* @__PURE__ */ pairIntIntTupleIntDictPair(first)(second)))(middleAlpha(first)(second));
  };
}
export function middleAlpha(first) {
  return (second) => {
    return keep(same(second)(/* @__PURE__ */ knownIntIntDictKnown(first)))(zetaDetermines(first)(second));
  };
}
export function zetaDetermines(first) {
  return (second) => {
    return keep(same(first)(/* @__PURE__ */ knownIntIntDictKnown(0 | 0)))(alphaWaits(first)(second));
  };
}
export function wrap(dictionary) {
  return dictionary.wrap;
}
export function waitsForBox(first) {
  return (second) => {
    return (third) => {
      return keep(/* @__PURE__ */ describe(/* @__PURE__ */ describeTuple(describeInt)(describeBox))(/* @__PURE__ */ pairIntIntTupleIntDictPair(first)(second)))(middleBox(first)(second)(third));
    };
  };
}
export function middleBox(first) {
  return (second) => {
    return (third) => {
      return keep(same(second)(/* @__PURE__ */ wrap(wrapIntBox)(first)(third)))(determinesBox(first)(second)(third));
    };
  };
}
export function determinesBox(first) {
  return (second) => {
    return (third) => {
      return keep(same(first)(/* @__PURE__ */ knownIntIntDictKnown(0 | 0)))(waitsForBox(first)(second)(third));
    };
  };
}
export function chain(dictionary) {
  return dictionary.chain;
}
export function describeChained(knownBCDict) {
  return (describeCDict) => {
    return { describe: ($chained) => {
      if ($chained.tag === "Chained") {
        const { _2: second } = $chained;
        return /* @__PURE__ */ describe(describeCDict)(/* @__PURE__ */ known(knownBCDict)(second));
      } else {
        throw new Error("Pattern match failure");
      }
    } };
  };
}
export function waitsForChain(first) {
  return (second) => {
    return keep(/* @__PURE__ */ describe(/* @__PURE__ */ describeChained(knownIntInt)(describeInt))(/* @__PURE__ */ chain(chainIntChainedInt)(first)(second)))(middleChain(first)(second));
  };
}
export function middleChain(first) {
  return (second) => {
    return keep(same(second)(/* @__PURE__ */ knownIntIntDictKnown(first)))(determinesChain(first)(second));
  };
}
export function determinesChain(first) {
  return (second) => {
    return keep(same(first)(/* @__PURE__ */ knownIntIntDictKnown(0 | 0)))(waitsForChain(first)(second));
  };
}
export const describeInt = { describe: ($int) => "int" };
const describeTupleIntIntDict = /* @__PURE__ */ describeTuple(describeInt)(describeInt);
export const pairIntTupleInt = { pair: (first) => (second) => ({
  tag: "Tuple",
  _1: first,
  _2: second
}) };
const pairIntIntTupleIntDictPair = /* @__PURE__ */ pair(pairIntTupleInt);
export const knownIntInt = { known: (value) => value };
const knownIntIntDictKnown = /* @__PURE__ */ known(knownIntInt);
const describeTupleIntIntDictDescribe = /* @__PURE__ */ describe(describeTupleIntIntDict);
export const wrapIntBox = { wrap: ($int) => (value) => ({
  tag: "Box",
  _1: value
}) };
export const describeBox = { describe: ($box) => "box" };
export const chainIntChainedInt = { chain: (first) => (second) => ({
  tag: "Chained",
  _1: first,
  _2: second
}) };
