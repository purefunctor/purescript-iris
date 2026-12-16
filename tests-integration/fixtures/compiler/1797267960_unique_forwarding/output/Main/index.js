import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Iris_Effect_Build from "../Iris.Effect.Build/index.js";
import * as Iris_Unique from "../Iris.Unique/index.js";
import * as $runtime from "../runtime.js";
export function configured(hasIntRDict) {
  return Iris_Effect_Build.sharedKeyed(configuredKey)(Iris_Effect_Build.lift((environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Pure",
          _1: hasIntRDict.getService(environment)
        };
      }
    };
  }));
}
export function sharer(uniqueADict) {
  return { run: /* @__PURE__ */ Iris_Effect_Build.shared(uniqueADict) };
}
const bindBuildRowStringDictBind = /* @__PURE__ */ Control_Bind.bind(Iris_Effect_Build.bindBuild);
const applicativeBuildRowStringDictPure = /* @__PURE__ */ Control_Applicative.pure(Iris_Effect_Build.applicativeBuild);
export const configuredKey = /* @__PURE__ */ Iris_Unique.unique(/* @__PURE__ */ $runtime.unique());
export const cached = /* @__PURE__ */ sharer(/* @__PURE__ */ $runtime.unique());
export const program = /* @__PURE__ */ (() => {
  const dependencies = /* @__PURE__ */ bindBuildRowStringDictBind(cached.run(/* @__PURE__ */ configured({ getService: (environment) => environment.config })))((first) => /* @__PURE__ */ bindBuildRowStringDictBind(cached.run(/* @__PURE__ */ applicativeBuildRowStringDictPure(9 | 0)))((second) => /* @__PURE__ */ applicativeBuildRowStringDictPure({ result: (first * (10 | 0) | 0) + second | 0 })));
  return Iris_Effect_Build.run(dependencies)((environment$1) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Pure",
          _1: environment$1.result
        };
      }
    };
  });
})();
