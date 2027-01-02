export function logger(hasLoggerServicesDict) {
  return ($environment) => 1 | 0;
}
export function metrics(hasMetricsServicesDict) {
  return ($environment) => 2 | 0;
}
export function shared(hasBundleLoggerMetricsRDict) {
  return (env) => ({
    log: logger(hasBundleLoggerMetricsRDict.service0)(env),
    count: metrics(hasBundleLoggerMetricsRDict.service1)(env)
  });
}
export function separate(hasLoggerRDict) {
  return (hasMetricsRDict) => {
    return (left) => (right) => ({
      log: logger(hasLoggerRDict)(left),
      count: metrics(hasMetricsRDict)(right)
    });
  };
}
