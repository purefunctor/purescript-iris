export function logger(hasLoggerRowDict) {
  return ($record) => 1 | 0;
}
export function metrics(hasMetricsRowDict) {
  return ($record) => 2 | 0;
}
export function shared(hasBundleLoggerMetricsRDict) {
  return (lacksRDict) => {
    return (env) => ({
      log: /* @__PURE__ */ logger(hasBundleLoggerMetricsRDict.service0)(env),
      count: /* @__PURE__ */ metrics(hasBundleLoggerMetricsRDict.service1)(env)
    });
  };
}
export function separate(hasLoggerRDict) {
  return (lacksRDict) => {
    return (hasMetricsRDict) => {
      return (lacksRDict$1) => {
        return (left) => (right) => ({
          log: /* @__PURE__ */ logger(hasLoggerRDict)(left),
          count: /* @__PURE__ */ metrics(hasMetricsRDict)(right)
        });
      };
    };
  };
}
