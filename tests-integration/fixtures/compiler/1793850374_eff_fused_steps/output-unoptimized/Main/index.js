import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import * as $foreign from "./foreign.js";
function lowered(hasOffsetServicesDict) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const environment$1 = environment;
        const offset = hasOffsetServicesDict.getService(environment$1);
        const effArgument = record(offset + (1 | 0) | 0);
        const environment$2 = environment;
        const first = effArgument();
        const effArgument$1 = record(first + (1 | 0) | 0);
        const environment$3 = environment$2;
        const second = effArgument$1();
        const environment$4 = environment$3;
        return {
          tag: "Bind",
          _1: pause(environment$4),
          _2: (third) => {
            return {
              tag: "Run",
              _1: () => {
                const effArgument$2 = record(second + third | 0);
                const fourth = effArgument$2();
                const effArgument$3 = complete(fourth);
                const value = effArgument$3();
                return {
                  tag: "Pure",
                  _1: value
                };
              }
            };
          }
        };
      }
    };
  };
}
function generic(monadMonadDict) {
  return (step) => (suspend) => (finish) => Control_Bind.bind(monadMonadDict.Bind1())(step(4 | 0))((first) => Control_Bind.bind(monadMonadDict.Bind1())(step(first + (1 | 0) | 0))((second) => Control_Bind.bind(monadMonadDict.Bind1())(suspend)((third) => Control_Bind.bind(monadMonadDict.Bind1())(step(second + third | 0))((fourth) => finish(fourth)))));
}
const record = $foreign["record"];
const later = $foreign["later"];
const complete = $foreign["complete"];
const pause = /* @__PURE__ */ (() => {
  return /* @__PURE__ */ Iris_Effect_Eff.async((callback) => {
    const $action = later((composeArgument) => callback({
      tag: "Right",
      _1: composeArgument
    }));
    return () => {
      $action();
      return (environment) => ({
        tag: "Pure",
        _1: Data_Unit.unit
      });
    };
  });
})();
export const runLowered = (() => {
  const effArgument = Iris_Effect_Environment.singleton({})({ reflectSymbol: ($proxy) => "Main.Offset" })({})(3 | 0);
  const effArgument$1 = lowered({ getService: (environment) => environment["Main.Offset"] });
  const $result = (environment$1) => {
    return {
      tag: "Run",
      _1: () => {
        return effArgument$1(effArgument);
      }
    };
  };
  return Iris_Effect_Eff.run($result);
})();
export const runGeneric = (() => {
  return Iris_Effect_Eff.run(generic(Iris_Effect_Eff.monadEff)((composeArgument) => {
    const effArgument = record(composeArgument);
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const value = effArgument();
          return {
            tag: "Pure",
            _1: value
          };
        }
      };
    };
  })(pause)((composeArgument$1) => {
    const effArgument$1 = complete(composeArgument$1);
    return (environment$1) => {
      return {
        tag: "Run",
        _1: () => {
          const value$1 = effArgument$1();
          return {
            tag: "Pure",
            _1: value$1
          };
        }
      };
    };
  }));
})();
