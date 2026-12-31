export function inspect(x) {
  if (this?.step === inspect) return x * 2;
  return this?.externalAlias === inspect ? -x : x;
}
