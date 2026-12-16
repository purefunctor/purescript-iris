import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Parallel_Class from "../Control.Parallel.Class/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Finance from "../Finance/index.js";
import * as Inventory from "../Inventory/index.js";
import * as Iris_Effect_Build from "../Iris.Effect.Build/index.js";
function application(hasConfigRDict) {
  return /* @__PURE__ */ Control_Parallel_Class.sequential(Iris_Effect_Build.parallelBuild)(/* @__PURE__ */ Control_Apply.apply(Iris_Effect_Build.applyParBuild)(/* @__PURE__ */ Data_Functor.map(Iris_Effect_Build.functorParBuild)((finance) => (inventory) => ({
    finance,
    inventory
  }))(/* @__PURE__ */ parallelParBuildREBuildDictParallel(/* @__PURE__ */ Finance.production(hasConfigRDict))))(/* @__PURE__ */ parallelParBuildREBuildDictParallel(/* @__PURE__ */ Inventory.production(hasConfigRDict))));
}
export function checkout(databaseLocation) {
  return (order) => {
    const effArgument = { settings: { databaseLocation } };
    const $function = Iris_Effect_Build.run(/* @__PURE__ */ application({ getService: (environment) => environment.settings }));
    const effArgument$2 = /* @__PURE__ */ Inventory.canShip({ getService: (environment$1) => environment$1.inventory })(order);
    const $result = (environment$2) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument$2(environment$2),
            _2: (paid) => {
              return {
                tag: "Run",
                _1: () => {
                  if (paid) {
                    return {
                      tag: "Throw",
                      _1: "Already paid"
                    };
                  } else {
                    return (/* @__PURE__ */ (($unit) => {
                      const effArgument$3 = /* @__PURE__ */ Finance.markPaid({ getService: (environment$3) => environment$3.finance })(order);
                      const $value = {
                        tag: "Bind",
                        _1: effArgument$3(environment$2),
                        _2: ($unit$1) => /* @__PURE__ */ Inventory.canShip({ getService: (environment$4) => environment$4.inventory })(order)(environment$2)
                      };
                      return () => {
                        return $value;
                      };
                    })(Data_Unit.unit))();
                  }
                }
              };
            }
          };
        }
      };
    };
    const effArgument$1 = $function($result);
    return (environment$5) => {
      return {
        tag: "Run",
        _1: () => {
          return effArgument$1(effArgument);
        }
      };
    };
  };
}
const parallelParBuildREBuildDictParallel = /* @__PURE__ */ Control_Parallel_Class.parallel(Iris_Effect_Build.parallelBuild);
