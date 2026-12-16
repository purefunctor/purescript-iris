import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Build from "../Iris.Effect.Build/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
export function program(open) {
  return (close) => {
    return (disconnect) => {
      return (startup) => {
        return (child) => {
          return (use) => {
            const services = /* @__PURE__ */ bindBuildRowStringDictBind(Iris_Effect_Build.resource(open)(($unit) => close))(($unit$1) => /* @__PURE__ */ bindBuildRowStringDictBind(Iris_Effect_Build.resource((environment) => ({
              tag: "Pure",
              _1: Data_Unit.unit
            }))(($unit$2) => disconnect))(($unit$3) => /* @__PURE__ */ Control_Bind.discard(Control_Bind.discardUnit)(Iris_Effect_Build.bindBuild)(Iris_Effect_Build.lift(startup))(($unit$4) => /* @__PURE__ */ Control_Applicative.pure(Iris_Effect_Build.applicativeBuild)({}))));
            const $function = Iris_Effect_Build.run(services);
            const effArgument = Iris_Effect_Eff.fork(Iris_Effect_Eff.fork(child));
            const $result = (environment$1) => {
              return {
                tag: "Run",
                _1: () => {
                  return {
                    tag: "Bind",
                    _1: effArgument(environment$1),
                    _2: ($fiber) => use(environment$1)
                  };
                }
              };
            };
            return $function($result);
          };
        };
      };
    };
  };
}
const bindBuildRowStringDictBind = /* @__PURE__ */ Control_Bind.bind(Iris_Effect_Build.bindBuild);
