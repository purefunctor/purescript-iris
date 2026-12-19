export function logger(hasLoggerServicesDict) {
  return ($environment) => 1 | 0;
}
export function metrics(hasMetricsServicesDict) {
  return ($environment) => 2 | 0;
}
export function shared(hasBundleLoggerMetricsRDict) {
  return (env) => ({
    log: /* @__PURE__ */ logger(hasBundleLoggerMetricsRDict.service0)(env),
    count: /* @__PURE__ */ metrics(hasBundleLoggerMetricsRDict.service1)(env)
  });
}
export function separate(hasLoggerRDict) {
  return (hasMetricsRDict) => {
    return (left) => (right) => ({
      log: /* @__PURE__ */ logger(hasLoggerRDict)(left),
      count: /* @__PURE__ */ metrics(hasMetricsRDict)(right)
    });
  };
}
