import "../Data.Array/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import { rangeImpl as Data_Array_rangeImpl } from "../Data.Array/foreign.js";
import { foldlArray as Data_Foldable_foldlArray } from "../Data.Foldable/foreign.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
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
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (failure) => report("uncaught " + failure) })((environment) => {
    return /* @__PURE__ */ $Run(() => {
      return /* @__PURE__ */ $Bind(counted(environment), (total) => {
        return /* @__PURE__ */ $Run(() => {
          const effArgument = report("total " + /* @__PURE__ */ Data_Show_showIntImpl(total));
          const $unit = effArgument();
          const effArgument$1 = () => {
            return { value: 0 | 0 };
          };
          const effects = effArgument$1();
          const effArgument$2 = ((effects$1) => {
            return Data_Foldable_foldlArray((action) => {
              return ($int) => {
                const effArgument$3 = () => {
                  const section133 = effects$1.value;
                  const $value = section133 + (1 | 0) | 0;
                  return effects$1.value = $value;
                };
                return (environment$1) => {
                  return /* @__PURE__ */ $Run(() => {
                    return /* @__PURE__ */ $Bind(action(environment$1), (firstValue) => {
                      return /* @__PURE__ */ $Run(() => {
                        const secondValue = effArgument$3();
                        return /* @__PURE__ */ $Pure(secondValue);
                      });
                    });
                  });
                };
              };
            })((environment$2) => /* @__PURE__ */ $Pure(0 | 0))(Data_Array_rangeImpl(1 | 0, 1e5 | 0));
          })(effects);
          return /* @__PURE__ */ $Bind(effArgument$2(environment), (last) => {
            return /* @__PURE__ */ $Run(() => {
              const effArgument$4 = () => {
                return effects.value;
              };
              const performed = effArgument$4();
              const effArgument$5 = report("effects " + (/* @__PURE__ */ Data_Show_showIntImpl(last) + (" " + /* @__PURE__ */ Data_Show_showIntImpl(performed))));
              const $unit$1 = effArgument$5();
              return /* @__PURE__ */ $Bind(mapped(environment), (mappedTotal) => {
                return /* @__PURE__ */ $Run(() => {
                  const effArgument$6 = report("mapped " + /* @__PURE__ */ Data_Show_showIntImpl(mappedTotal));
                  const $unit$2 = effArgument$6();
                  return /* @__PURE__ */ $Bind(applied(environment), (appliedTotal) => {
                    return /* @__PURE__ */ $Run(() => {
                      const effArgument$7 = report("applied " + /* @__PURE__ */ Data_Show_showIntImpl(appliedTotal));
                      const value = effArgument$7();
                      return /* @__PURE__ */ $Pure(value);
                    });
                  });
                });
              });
            });
          });
        });
      });
    });
  }));
}
const showIntDictShow = Data_Show_showIntImpl;
const counted = /* @__PURE__ */ (() => {
  return Data_Foldable_foldlArray((action) => {
    return ($int) => {
      return (environment) => {
        return /* @__PURE__ */ $Run(() => {
          return /* @__PURE__ */ $Bind(action(environment), (value) => /* @__PURE__ */ $Pure(value + (1 | 0) | 0));
        });
      };
    };
  })((environment$1) => /* @__PURE__ */ $Pure(0 | 0))(Data_Array_rangeImpl(1 | 0, 1e5 | 0));
})();
const mapped = /* @__PURE__ */ (() => {
  return Data_Foldable_foldlArray((action) => {
    return ($int) => {
      return (environment) => {
        return /* @__PURE__ */ $Run(() => {
          return /* @__PURE__ */ $Bind(action(environment), (mappedValue) => /* @__PURE__ */ $Pure(mappedValue + (1 | 0) | 0));
        });
      };
    };
  })((environment$1) => /* @__PURE__ */ $Pure(0 | 0))(Data_Array_rangeImpl(1 | 0, 1e5 | 0));
})();
const applied = /* @__PURE__ */ (() => {
  return Data_Foldable_foldlArray((action) => {
    return ($int) => {
      const effArgument = /* @__PURE__ */ Data_Semiring.add(Data_Semiring.semiringInt);
      return (environment) => {
        return /* @__PURE__ */ $Run(() => {
          return /* @__PURE__ */ $Bind(action(environment), (mappedValue) => {
            return /* @__PURE__ */ $Run(() => {
              const appliedFunction = effArgument(mappedValue);
              return /* @__PURE__ */ $Pure(appliedFunction(1 | 0));
            });
          });
        });
      };
    };
  })((environment$1) => /* @__PURE__ */ $Pure(0 | 0))(Data_Array_rangeImpl(1 | 0, 1e5 | 0));
})();
