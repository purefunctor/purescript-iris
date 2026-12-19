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
export function multiple(hasBundleHttpConsoleServicesDict) {
  return (environment) => ({
    console: /* @__PURE__ */ lookup(hasBundleHttpConsoleServicesDict.service1)(environment),
    http: /* @__PURE__ */ lookup(hasBundleHttpConsoleServicesDict.service0)(environment)
  });
}
export function delayed(hasConsoleRowDict) {
  return /* @__PURE__ */ lookup(hasConsoleRowDict);
}
export const inferredValue = /* @__PURE__ */ inferred({ getService: (environment) => environment.logger })({ logger: 37 | 0 });
export const multipleValue = /* @__PURE__ */ multiple({
  service0: { getService: (environment) => environment.network },
  service1: { getService: (environment$1) => environment$1.logger }
})({
  logger: 19 | 0,
  network: 23 | 0
});
export const delayedValue = /* @__PURE__ */ delayed({ getService: (environment) => environment.logger })({
  network: 4 | 0,
  logger: 61 | 0
});
