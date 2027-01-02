import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
export function whenConfigured(configuration) {
  return (reference) => {
    const effArgument = configuration.enabled;
    const $value = configuration.value;
    const effArgument$1 = () => {
      reference.value = $value;
      return Data_Unit.unit;
    };
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          let value;
          if (effArgument) {
            value = effArgument$1();
          } else {
            value = Data_Unit.unit;
          }
          return {
            tag: "Pure",
            _1: value
          };
        }
      };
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
      return {
        tag: "Run",
        _1: () => {
          let value;
          if (effArgument) {
            value = effArgument$1();
          } else {
            value = Data_Unit.unit;
          }
          return {
            tag: "Pure",
            _1: value
          };
        }
      };
    };
  };
}
export function failWhen(condition) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        if (condition) {
          return {
            tag: "Throw",
            _1: "failure"
          };
        } else {
          return {
            tag: "Pure",
            _1: Data_Unit.unit
          };
        }
      }
    };
  };
}
export function step(reference) {
  return (limit) => {
    const effArgument = () => {
      return reference.value;
    };
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const current = effArgument();
          const effArgument$1 = current < limit;
          const $value = current + (1 | 0) | 0;
          const effArgument$2 = () => {
            reference.value = $value;
            return Data_Unit.unit;
          };
          if (effArgument$1) {
            effArgument$2();
          } else {}
          const effArgument$3 = !(current < limit);
          const effArgument$4 = () => {
            reference.value = 0 | 0;
            return Data_Unit.unit;
          };
          if (effArgument$3) {
            effArgument$4();
          } else {}
          const effArgument$5 = () => {
            return reference.value;
          };
          const value = effArgument$5();
          return {
            tag: "Pure",
            _1: value
          };
        }
      };
    };
  };
}
export const run = Iris_Effect_Eff.run;
