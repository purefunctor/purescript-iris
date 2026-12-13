export function logger(hasLoggerRowDict) {
  return ($record) => 1 | 0;
}
export function metrics(hasMetricsRowDict) {
  return ($record) => 2 | 0;
}
export function shared(hasBundleMetricsLoggerRowDict) {
  return (env) => ({
    log: /* @__PURE__ */ logger(hasBundleMetricsLoggerRowDict.service1)(env),
    count: /* @__PURE__ */ metrics(hasBundleMetricsLoggerRowDict.service0)(env)
  });
}
export function separate(hasLoggerRowDict) {
  return (hasMetricsRowDict) => {
    return (left) => (right) => ({
      log: /* @__PURE__ */ logger(hasLoggerRowDict)(left),
      count: /* @__PURE__ */ metrics(hasMetricsRowDict)(right)
    });
  };
}
