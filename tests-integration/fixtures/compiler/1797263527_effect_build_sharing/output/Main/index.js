import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Parallel_Class from "../Control.Parallel.Class/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Iris_Effect_Build from "../Iris.Effect.Build/index.js";
export function programs(open) {
  return (close) => {
    return (mark) => {
      const recipe = /* @__PURE__ */ Data_Functor.map(Iris_Effect_Build.functorBuild)((database) => ({ database }))(Iris_Effect_Build.resource(open)(close));
      const production = (name) => {
        return (source) => {
          return /* @__PURE__ */ Control_Bind.discard(Control_Bind.discardUnit)(Iris_Effect_Build.bindBuild)(Iris_Effect_Build.lift(mark(name)))(($unit) => {
            return Iris_Effect_Build.provide(source)((environment) => {
              return {
                tag: "Run",
                _1: () => {
                  return {
                    tag: "Pure",
                    _1: environment.database
                  };
                }
              };
            });
          });
        };
      };
      const checkout = (inventory) => {
        return Iris_Effect_Build.run(((inventory$1) => /* @__PURE__ */ bindBuildRowStringDictBind(Iris_Effect_Build.memoize(recipe))((database$1) => /* @__PURE__ */ Control_Parallel_Class.sequential(Iris_Effect_Build.parallelBuild)(/* @__PURE__ */ Control_Apply.apply(Iris_Effect_Build.applyParBuild)(/* @__PURE__ */ Data_Functor.map(Iris_Effect_Build.functorParBuild)((first) => (second) => ({ result: (first * (10 | 0) | 0) + second | 0 }))(/* @__PURE__ */ parallelParBuildRowStringBuildDictParallel(production("finance")(database$1))))(/* @__PURE__ */ parallelParBuildRowStringBuildDictParallel(inventory$1(database$1))))))(inventory))((environment$1) => {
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
      };
      const $field = checkout(production("inventory"));
      const composeInner = production("inventory");
      const $result = (composeArgument) => /* @__PURE__ */ Iris_Effect_Build.fresh(/* @__PURE__ */ composeInner(composeArgument));
      return {
        shared: $field,
        fresh: checkout($result),
        distinct: checkout(($build) => /* @__PURE__ */ bindBuildRowStringDictBind(Iris_Effect_Build.memoize(recipe))(production("inventory")))
      };
    };
  };
}
const bindBuildRowStringDictBind = /* @__PURE__ */ Control_Bind.bind(Iris_Effect_Build.bindBuild);
const parallelParBuildRowStringBuildDictParallel = /* @__PURE__ */ Control_Parallel_Class.parallel(Iris_Effect_Build.parallelBuild);
