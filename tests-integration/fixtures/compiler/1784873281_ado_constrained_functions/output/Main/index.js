export const Tuple = ($value0) => ($value1) => ({
  tag: "Tuple",
  _1: $value0,
  _2: $value1
});
export function pure(dictionary) {
  return dictionary.pure;
}
export function map(dictionary) {
  return dictionary.map;
}
export function apply(dictionary) {
  return dictionary.apply;
}
export function usingMapApply(operationsEffectDict) {
  return operationsEffectDict.apply(operationsEffectDict.map((first) => (second) => ({
    tag: "Tuple",
    _1: first,
    _2: second
  }))(operationsEffectDict.pure(1 | 0)))(operationsEffectDict.pure("two"));
}
export function usingPure(operationsEffectDict) {
  return operationsEffectDict.pure(1 | 0);
}
