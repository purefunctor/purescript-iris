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
  return bind(operationsEffectDict)(pure(operationsEffectDict)(1 | 0))((value) => pure(operationsEffectDict)(value));
}
export function usingDiscard(operationsEffectDict) {
  return discard(operationsEffectDict)(pure(operationsEffectDict)("ignored"))(($string) => pure(operationsEffectDict)(1 | 0));
}
