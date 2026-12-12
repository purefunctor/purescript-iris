export function lookup(hasServiceServicesDict) {
  return hasServiceServicesDict.getService;
}
export function inferred(hasConsoleServicesDict) {
  return (environment) => {
    const $scrutinee = /* @__PURE__ */ lookup(hasConsoleServicesDict)(environment);
    const value = $scrutinee;
    return value;
  };
}
export function multiple(hasHttpServicesDict) {
  return (hasConsoleServicesDict) => {
    return (environment) => ({
      console: /* @__PURE__ */ lookup(hasConsoleServicesDict)(environment),
      http: /* @__PURE__ */ lookup(hasHttpServicesDict)(environment)
    });
  };
}
export function delayed(hasConsoleRowDict) {
  return /* @__PURE__ */ lookup(hasConsoleRowDict);
}
export const inferredValue = /* @__PURE__ */ inferred({ getService: (environment) => environment.logger })({ logger: 37 | 0 });
export const multipleValue = /* @__PURE__ */ multiple({ getService: (environment) => environment.network })({ getService: (environment$1) => environment$1.logger })({
  logger: 19 | 0,
  network: 23 | 0
});
export const delayedValue = /* @__PURE__ */ delayed({ getService: (environment) => environment.logger })({
  network: 4 | 0,
  logger: 61 | 0
});
