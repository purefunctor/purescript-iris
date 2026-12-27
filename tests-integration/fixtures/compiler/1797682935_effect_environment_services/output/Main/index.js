import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
const $Bind = ($value0, $value1) => ({
  tag: "Bind",
  _1: $value0,
  _2: $value1
});
const $Pure = ($value0) => ({
  tag: "Pure",
  _1: $value0
});
const $Run = ($value0) => ({
  tag: "Run",
  _1: $value0
});
function record(hasMetricsServicesDict) {
  return (environment) => {
    return /* @__PURE__ */ $Run(() => {
      const lookups = hasMetricsServicesDict.getService(environment);
      const effArgument = () => {
        const section123 = lookups.value;
        const $value = section123 + (1 | 0) | 0;
        lookups.value = $value;
        return Data_Unit.unit;
      };
      const value = effArgument();
      return /* @__PURE__ */ $Pure(value);
    });
  };
}
function lookup(hasPoolServicesDict) {
  return (bookId) => {
    return (environment) => {
      return /* @__PURE__ */ $Run(() => {
        const name = hasPoolServicesDict.getService(environment);
        const $result = name + ("#" + /* @__PURE__ */ Data_Show_showIntImpl(bookId));
        return /* @__PURE__ */ $Pure($result);
      });
    };
  };
}
function live(hasBundlePoolMetricsServicesDict) {
  return (environment) => {
    return /* @__PURE__ */ $Run(() => {
      return /* @__PURE__ */ $Bind(/* @__PURE__ */ $Pure(environment), (mappedValue) => /* @__PURE__ */ $Pure(mappedValue));
    });
  };
}
function title(hasCatalogueServicesDict) {
  return (bookId) => {
    const $function = Iris_Effect_Eff.within(hasCatalogueServicesDict)(newtypeCatalogueEnvironmentServices);
    const effArgument = /* @__PURE__ */ record({ getService: (environment) => environment["Main.Metrics"] });
    const $result = (environment$1) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument(environment$1), ($unit) => {
          return /* @__PURE__ */ $Run(() => {
            return /* @__PURE__ */ $Pure(environment$1["Main.Pool"] + ("#" + /* @__PURE__ */ Data_Show_showIntImpl(bookId)));
          });
        });
      });
    };
    return /* @__PURE__ */ $function($result);
  };
}
export function run(report) {
  return () => {
    const lookups = { value: 0 | 0 };
    const environment = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Metrics")(lookups)(Iris_Effect_Environment_insertKey("Main.Unrelated")(0 | 0)(Iris_Effect_Environment.none));
    const effArgument = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Pool")("primary")(environment);
    const effArgument$1 = (environment$1) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(/* @__PURE__ */ $Pure(environment$1), (mappedValue) => /* @__PURE__ */ $Pure(mappedValue));
      });
    };
    const program = (environment$2) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument$1(effArgument), (catalogue) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$2 = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Catalogue")(catalogue)(Iris_Effect_Environment_insertKey("Main.Pool")("shadow")(Iris_Effect_Environment.none));
            const effArgument$3 = /* @__PURE__ */ title({ getService: (environment$3) => environment$3["Main.Catalogue"] })(1 | 0);
            return /* @__PURE__ */ $Bind(effArgument$3(effArgument$2), (first) => {
              return /* @__PURE__ */ $Run(() => {
                const effArgument$4 = /* @__PURE__ */ title({ getService: (environment$4) => environment$4["Main.Catalogue"] })(2 | 0);
                return /* @__PURE__ */ $Bind(effArgument$4(effArgument$2), (second) => {
                  return /* @__PURE__ */ $Run(() => {
                    const effArgument$5 = report(first + (" " + second));
                    const value = effArgument$5();
                    return /* @__PURE__ */ $Pure(value);
                  });
                });
              });
            });
          });
        });
      });
    };
    return (/* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(program)(($exit) => {
      return () => {
        const count = lookups.value;
        return report("lookups " + /* @__PURE__ */ Data_Show_showIntImpl(count))();
      };
    })))();
  };
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
const showIntDictShow = Data_Show_showIntImpl;
export const newtypeCatalogueEnvironmentServices = { Coercible0: () => ({}) };
