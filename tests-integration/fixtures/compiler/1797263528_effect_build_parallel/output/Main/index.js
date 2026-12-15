import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Parallel_Class from "../Control.Parallel.Class/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Iris_Effect_Build from "../Iris.Effect.Build/index.js";
export function concurrent(left) {
  return (right) => {
    return Iris_Effect_Build.run(/* @__PURE__ */ Control_Parallel_Class.sequential(Iris_Effect_Build.parallelBuild)(/* @__PURE__ */ Control_Apply.apply(Iris_Effect_Build.applyParBuild)(/* @__PURE__ */ Data_Functor.map(Iris_Effect_Build.functorParBuild)(($unit) => ($unit$1) => ({}))(/* @__PURE__ */ parallelParBuildRowStringBuildDictParallel(Iris_Effect_Build.lift(left))))(/* @__PURE__ */ parallelParBuildRowStringBuildDictParallel(Iris_Effect_Build.lift(right)))));
  };
}
export function serial(left) {
  return (right) => {
    return Iris_Effect_Build.run(/* @__PURE__ */ Control_Apply.apply(Iris_Effect_Build.applyBuild)(/* @__PURE__ */ Data_Functor.map(Iris_Effect_Build.functorBuild)(($unit) => ($unit$1) => ({}))(Iris_Effect_Build.lift(left)))(Iris_Effect_Build.lift(right)));
  };
}
const parallelParBuildRowStringBuildDictParallel = /* @__PURE__ */ Control_Parallel_Class.parallel(Iris_Effect_Build.parallelBuild);
