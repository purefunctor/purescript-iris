export function logLine(hasLoggerServicesDict) {
  return (message) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const write = (0, hasLoggerServicesDict.getService)(environment);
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
