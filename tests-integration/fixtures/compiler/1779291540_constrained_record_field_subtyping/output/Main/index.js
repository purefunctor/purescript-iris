export function recordDef(dictionary) {
  return dictionary.recordDef;
}
export function recordDefRowList(dictionary) {
  return dictionary.recordDefRowList;
}
export function recordDef1(recordDefRowListTokenRowRowListDict) {
  return { recordDef: ($interface) => (token) => (row) => recordDefRowListTokenRowRowListDict.recordDefRowList($interface)(token)(row)("Proxy") };
}
