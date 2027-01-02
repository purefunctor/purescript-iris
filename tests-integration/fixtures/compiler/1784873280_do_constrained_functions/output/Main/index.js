export function pure(dictionary) {
  return dictionary.pure;
}
export function bind(dictionary) {
  return dictionary.bind;
}
export function discard(dictionary) {
  return dictionary.discard;
}
export function usingBind(operationsEffectDict) {
  return operationsEffectDict.bind(operationsEffectDict.pure(1 | 0))((value) => operationsEffectDict.pure(value));
}
export function usingDiscard(operationsEffectDict) {
  return operationsEffectDict.discard(operationsEffectDict.pure("ignored"))(($string) => operationsEffectDict.pure(1 | 0));
}
