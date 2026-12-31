export function logLine(hasLoggerServicesDict) {
  return (message) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const getService = hasLoggerServicesDict.getService;
          const write = getService(environment);
          const effArgument = write(message);
          const value = effArgument();
          return {
            tag: "Pure",
            _1: value
          };
        }
      };
    };
  };
}
