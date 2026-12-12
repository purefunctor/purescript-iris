export function logLine(hasLoggerServicesDict) {
  return (message) => {
    return (environment) => {
      const $value = hasLoggerServicesDict.getService(environment);
      return () => {
        const syncArgument = $value(message);
        return syncArgument();
      };
    };
  };
}
