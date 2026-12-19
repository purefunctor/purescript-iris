import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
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
          return {
            tag: "Pure",
            _1: value
          };
        }
      };
    };
  };
}
export const run = Iris_Effect_Eff.run(Iris_Effect_Environment.none);
