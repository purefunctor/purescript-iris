export function logLine(hasLoggerServicesDict) {
  return (message) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const environment$1 = environment;
          const write = hasLoggerServicesDict.getService(environment$1);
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
