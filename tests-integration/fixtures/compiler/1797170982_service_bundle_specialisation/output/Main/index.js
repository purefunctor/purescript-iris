export function read(hasBundleTagABundleDict) {
  return (env) => ({
    tag: hasBundleTagABundleDict.service1.getService(env),
    clock: hasBundleTagABundleDict.service2.getService(env)
  });
}
export function reordered(hasBundleClockTagIntDict) {
  return (env) => {
    const service1Dict = hasBundleClockTagIntDict.service1;
    return /* @__PURE__ */ read({
      service0: service1Dict,
      service1: service1Dict,
      service2: hasBundleClockTagIntDict.service0
    })(env);
  };
}
export const result = /* @__PURE__ */ reordered({
  service0: { getService: (environment) => environment.clock },
  service1: { getService: (environment$1) => environment$1.tag }
})({
  tag: 7 | 0,
  clock: 31 | 0
});
