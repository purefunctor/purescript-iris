import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
export function read(hasBundleTagABundleDict) {
  return (env) => ({
    tag: (0, hasBundleTagABundleDict.service1.getService)(env),
    clock: (0, hasBundleTagABundleDict.service2.getService)(env)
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
export const result = /* @__PURE__ */ (() => {
  const env = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Tag")(7 | 0)(Iris_Effect_Environment_insertKey("Main.Clock")(31 | 0)(Iris_Effect_Environment.none));
  return {
    tag: env["Main.Tag"],
    clock: env["Main.Clock"]
  };
})();
