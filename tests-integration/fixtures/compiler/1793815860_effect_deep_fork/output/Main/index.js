import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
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
function nestedForks(depth) {
  return (environment) => {
    return /* @__PURE__ */ $Run(() => {
      if (depth === (0 | 0)) {
        return /* @__PURE__ */ $Pure(719 | 0);
      } else {
        const effArgument = Iris_Effect_Eff.fork(nestedForks(depth - (1 | 0) | 0));
        return /* @__PURE__ */ $Bind(effArgument(environment), (child) => Iris_Effect_Eff.join(child)(environment));
      }
    });
  };
}
function countdown(remaining) {
  if (remaining === (0 | 0)) {
    return (environment) => /* @__PURE__ */ $Pure(0 | 0);
  } else {
    return (environment$1) => {
      return /* @__PURE__ */ $Run(() => {
        const effArgument = countdown(remaining - (1 | 0) | 0);
        return /* @__PURE__ */ $Bind(effArgument(environment$1), (next) => /* @__PURE__ */ $Pure(next + (1 | 0) | 0));
      });
    };
  }
}
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(((report$1) => {
    const effArgument = nestedForks(1e4 | 0);
    return (environment) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument(environment), (forked) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$1 = report$1("nested forks " + /* @__PURE__ */ Data_Show_showIntImpl(forked));
            const $unit = effArgument$1();
            const effArgument$2 = countdown(1e5 | 0);
            return /* @__PURE__ */ $Bind(effArgument$2(environment), (counted) => {
              return /* @__PURE__ */ $Run(() => {
                const effArgument$3 = report$1("binds " + /* @__PURE__ */ Data_Show_showIntImpl(counted));
                const value = effArgument$3();
                return /* @__PURE__ */ $Pure(value);
              });
            });
          });
        });
      });
    };
  })(report)));
}
const showIntDictShow = Data_Show_showIntImpl;
