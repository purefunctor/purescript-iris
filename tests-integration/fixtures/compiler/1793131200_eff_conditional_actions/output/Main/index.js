import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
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
export function whenConfigured(configuration) {
  return (reference) => {
    const effArgument = configuration.enabled;
    const $value = configuration.value;
    const effArgument$1 = () => {
      reference.value = $value;
      return Data_Unit.unit;
    };
    return (environment) => {
      return /* @__PURE__ */ $Run(() => {
        let value;
        if (effArgument) {
          value = effArgument$1();
        } else {
          value = Data_Unit.unit;
        }
        return /* @__PURE__ */ $Pure(value);
      });
    };
  };
}
export function unlessConfigured(configuration) {
  return (reference) => {
    const effArgument = !configuration.enabled;
    const $value = configuration.value;
    const effArgument$1 = () => {
      reference.value = $value;
      return Data_Unit.unit;
    };
    return (environment) => {
      return /* @__PURE__ */ $Run(() => {
        let value;
        if (effArgument) {
          value = effArgument$1();
        } else {
          value = Data_Unit.unit;
        }
        return /* @__PURE__ */ $Pure(value);
      });
    };
  };
}
export function failWhen(condition) {
  return (environment) => {
    return /* @__PURE__ */ $Run(() => {
      if (condition) {
        return {
          tag: "Throw",
          _1: "failure"
        };
      } else {
        return /* @__PURE__ */ $Pure(Data_Unit.unit);
      }
    });
  };
}
export function step(reference) {
  return (limit) => {
    const effArgument = () => {
      return reference.value;
    };
    return (environment) => {
      return /* @__PURE__ */ $Run(() => {
        const current = effArgument();
        const $value = current + (1 | 0) | 0;
        const effArgument$1 = () => {
          reference.value = $value;
          return Data_Unit.unit;
        };
        if (current < limit) {
          effArgument$1();
        } else {}
        const effArgument$2 = () => {
          reference.value = 0 | 0;
          return Data_Unit.unit;
        };
        if (!(current < limit)) {
          effArgument$2();
        } else {}
        const effArgument$3 = () => {
          return reference.value;
        };
        const value = effArgument$3();
        return /* @__PURE__ */ $Pure(value);
      });
    };
  };
}
export const run = Iris_Effect_Eff.run;
