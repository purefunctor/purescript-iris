export function logger(hasLoggerRowDict) {
  return ($record) => 1 | 0;
}
export function metrics(hasMetricsRowDict) {
  return ($record) => 2 | 0;
}
export function shared(hasMetricsRowDict) {
  return (hasLoggerRowDict) => {
    return (env) => ({
      log: /* @__PURE__ */ logger(hasLoggerRowDict)(env),
      count: /* @__PURE__ */ metrics(hasMetricsRowDict)(env)
    });
  };
}
export function separate(hasLoggerRowDict) {
  return (hasMetricsRowDict) => {
    return (left) => (right) => ({
      log: /* @__PURE__ */ logger(hasLoggerRowDict)(left),
      count: /* @__PURE__ */ metrics(hasMetricsRowDict)(right)
    });
  };
}
