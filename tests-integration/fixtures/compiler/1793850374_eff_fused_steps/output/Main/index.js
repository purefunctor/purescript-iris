import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
import * as $foreign from "./foreign.js";
function lowered(hasOffsetServicesDict) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const getService = hasOffsetServicesDict.getService;
        const offset = getService(environment);
        const effArgument = record(offset + (1 | 0) | 0);
        const first = effArgument();
        const effArgument$1 = record(first + (1 | 0) | 0);
        const second = effArgument$1();
        return {
          tag: "Bind",
          _1: pause(environment),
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
  return (step) => (suspend) => (finish) => /* @__PURE__ */ Control_Bind.bind(/* @__PURE__ */ monadMonadDict.Bind1())(step(4 | 0))((first) => /* @__PURE__ */ Control_Bind.bind(/* @__PURE__ */ monadMonadDict.Bind1())(step(first + (1 | 0) | 0))((second) => /* @__PURE__ */ Control_Bind.bind(/* @__PURE__ */ monadMonadDict.Bind1())(suspend)((third) => /* @__PURE__ */ Control_Bind.bind(/* @__PURE__ */ monadMonadDict.Bind1())(step(second + third | 0))((fourth) => finish(fourth)))));
}
const record = $foreign["record"];
const later = $foreign["later"];
const complete = $foreign["complete"];
const pause = /* @__PURE__ */ (() => {
  return /* @__PURE__ */ Iris_Effect_Eff.async((callback) => {
    const $action = later((composeArgument) => /* @__PURE__ */ callback({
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
export const runLowered = /* @__PURE__ */ (() => {
  const $function = Iris_Effect_Eff.run;
  const effArgument = Iris_Effect_Environment_insertKey("Main.Offset")(3 | 0)(Iris_Effect_Environment.none);
  const effArgument$1 = /* @__PURE__ */ lowered({ getService: (environment) => environment["Main.Offset"] });
  const $result = (environment$1) => {
    return {
      tag: "Run",
      _1: () => {
        return effArgument$1(effArgument);
      }
    };
  };
  return $function($result);
})();
export const runGeneric = /* @__PURE__ */ (() => {
  return Iris_Effect_Eff.run(/* @__PURE__ */ generic(Iris_Effect_Eff.monadEff)((composeArgument) => {
    const effArgument = /* @__PURE__ */ record(composeArgument);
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
    const effArgument$1 = /* @__PURE__ */ complete(composeArgument$1);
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
