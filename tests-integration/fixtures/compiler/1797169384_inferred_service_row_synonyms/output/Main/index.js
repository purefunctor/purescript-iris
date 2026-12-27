export function logger(hasLoggerServicesDict) {
  return ($environment) => 1 | 0;
}
export function metrics(hasMetricsServicesDict) {
  return ($environment) => 2 | 0;
}
export function shared(hasBundleLoggerMetricsRDict) {
  return (env) => {
    const hasLoggerServicesDict = hasBundleLoggerMetricsRDict.service0;
    const $result = 1 | 0;
    const hasMetricsServicesDict = hasBundleLoggerMetricsRDict.service1;
    const $result$1 = 2 | 0;
    return {
      log: $result,
      count: $result$1
    };
  };
}
export function separate(hasLoggerRDict) {
  return (hasMetricsRDict) => {
    return (left) => (right) => ({
      log: 1 | 0,
      count: 2 | 0
    });
  };
}
