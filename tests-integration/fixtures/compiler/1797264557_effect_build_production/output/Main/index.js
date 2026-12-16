import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Parallel_Class from "../Control.Parallel.Class/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Finance from "../Finance/index.js";
import * as Inventory from "../Inventory/index.js";
import * as Iris_Effect_Build from "../Iris.Effect.Build/index.js";
import * as Iris_Unique from "../Iris.Unique/index.js";
import * as $runtime from "../runtime.js";
function checkout(inventory) {
  const application = /* @__PURE__ */ Control_Parallel_Class.sequential(Iris_Effect_Build.parallelBuild)(/* @__PURE__ */ Control_Apply.apply(Iris_Effect_Build.applyParBuild)(/* @__PURE__ */ Data_Functor.map(Iris_Effect_Build.functorParBuild)((finance) => (stock) => ({
    finance,
    stock
  }))(/* @__PURE__ */ parallelParBuildRowStringBuildDictParallel(Finance.production)))(/* @__PURE__ */ parallelParBuildRowStringBuildDictParallel(inventory)));
  return Iris_Effect_Build.run(application)((environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Pure",
          _1: {
            first: environment.finance,
            second: environment.stock
          }
        };
      }
    };
  });
}
const parallelParBuildRowStringBuildDictParallel = /* @__PURE__ */ Control_Parallel_Class.parallel(Iris_Effect_Build.parallelBuild);
const bindBuildRowStringDictBind = /* @__PURE__ */ Control_Bind.bind(Iris_Effect_Build.bindBuild);
const applicativeBuildRowStringDictPure = /* @__PURE__ */ Control_Applicative.pure(Iris_Effect_Build.applicativeBuild);
export const shared = checkout(Inventory.production);
export const separate = checkout(Iris_Effect_Build.fresh(Inventory.production));
export const replica = checkout(Inventory.replica);
const key = /* @__PURE__ */ Iris_Unique.unique(/* @__PURE__ */ $runtime.unique());
export const keyed = /* @__PURE__ */ (() => {
  const dependencies = /* @__PURE__ */ bindBuildRowStringDictBind(Iris_Effect_Build.sharedKeyed(key)(/* @__PURE__ */ applicativeBuildRowStringDictPure(7 | 0)))((first) => /* @__PURE__ */ bindBuildRowStringDictBind(Iris_Effect_Build.sharedKeyed(key)(/* @__PURE__ */ applicativeBuildRowStringDictPure(9 | 0)))((second) => /* @__PURE__ */ applicativeBuildRowStringDictPure({ result: (first * (10 | 0) | 0) + second | 0 })));
  return Iris_Effect_Build.run(dependencies)((environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Pure",
          _1: environment.result
        };
      }
    };
  });
})();
