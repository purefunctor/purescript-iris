import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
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
  service0: { getService: (environment) => environment["Main.Clock"] },
  service1: { getService: (environment$1) => environment$1["Main.Tag"] }
})(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Tag" })({})({})({ reflectSymbol: ($proxy) => "Main.Clock" })({})({}))(7 | 0)(31 | 0));
