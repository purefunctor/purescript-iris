import "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
function $Bind($value0, $value1) {
  return {
    tag: "Bind",
    _1: $value0,
    _2: $value1
  };
}
function $Pure($value0) {
  return {
    tag: "Pure",
    _1: $value0
  };
}
function $Run($value0) {
  return {
    tag: "Run",
    _1: $value0
  };
}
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
  const $action = Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(((report$1) => {
    const effArgument = nestedForks(1e4 | 0);
    return (environment) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument(environment), (forked) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$1 = report$1("nested forks " + /* @__PURE__ */ Data_Show_showIntImpl(forked));
            effArgument$1();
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
  })(report));
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
