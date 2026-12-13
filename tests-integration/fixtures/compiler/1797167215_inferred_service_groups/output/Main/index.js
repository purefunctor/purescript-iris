export function combined(hasClockServicesDict) {
  return (hasLoggerServicesDict) => {
    return (hasTimeServicesDict) => {
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            const first = hasClockServicesDict.getService(environment);
            const offset = hasLoggerServicesDict.getService(environment);
            const second = hasTimeServicesDict.getService(environment);
            const $result$2 = (first + offset | 0) + second | 0;
            const $result$1 = $result$2;
            const $result = $result$1;
            return {
              tag: "Pure",
              _1: $result
            };
          }
        };
      };
    };
  };
}
export function separate(hasClockServicesDict) {
  return (hasTimeServicesDict) => {
    return {
      first: (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Pure",
              _1: hasClockServicesDict.getService(environment)
            };
          }
        };
      },
      second: (environment$1) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Pure",
              _1: hasTimeServicesDict.getService(environment$1)
            };
          }
        };
      }
    };
  };
}
