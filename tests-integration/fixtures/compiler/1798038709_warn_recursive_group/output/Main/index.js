export const Proxy = "Proxy";
export function warnedPair(warnBesideQuoteABesideDict) {
  return ($a) => ($b) => 0 | 0;
}
export function mutualFirst(x) {
  return (y) => {
    return /* @__PURE__ */ warnedPair({})(x)(mutualSecond(x)(y));
  };
}
export function mutualSecond(x) {
  return (y) => {
    const $scrutinee = mutualFirst(x)(y);
    return y;
  };
}
export function single(x) {
  let $argument0 = x;
  while (true) {
    const $currentArgument0 = $argument0;
    const $scrutinee = /* @__PURE__ */ warnedPair({})($currentArgument0)($currentArgument0);
    if ($scrutinee === (0 | 0)) {
      return 0 | 0;
    }
    $argument0 = $currentArgument0;
    continue;
  }
}
export function determined(x) {
  let $argument0 = x;
  while (true) {
    const $currentArgument0 = $argument0;
    const $scrutinee = /* @__PURE__ */ warnedPair({})($currentArgument0)("text");
    if ($scrutinee === (0 | 0)) {
      return 0 | 0;
    }
    $argument0 = 0 | 0;
    continue;
  }
}
export function message(warnMessageDict) {
  return ($proxy) => 0 | 0;
}
export function messageVariable(proxy) {
  let $argument0 = proxy;
  while (true) {
    const $currentArgument0 = $argument0;
    const $scrutinee = /* @__PURE__ */ message({})($currentArgument0);
    if ($scrutinee === (0 | 0)) {
      return 0 | 0;
    }
    $argument0 = $currentArgument0;
    continue;
  }
}
