import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Iris_Effect_Build from "../Iris.Effect.Build/index.js";
import * as Iris_Unique from "../Iris.Unique/index.js";
import * as $foreign from "./foreign.js";
import * as $runtime from "../runtime.js";
function connect(hasConfigRDict) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const config = hasConfigRDict.getService(environment);
        let $result;
        const $scrutinee = config.databaseLocation;
        $case: {
          if ($scrutinee === "Memory") {
            $result = ":memory:";
            break $case;
          }
          if ($scrutinee.tag === "Path") {
            const { _1: file } = $scrutinee;
            $result = file;
            break $case;
          }
          throw new Error("Pattern match failure");
        }
        const path = $result;
        const effArgument = open(path);
        const value = effArgument();
        return {
          tag: "Pure",
          _1: value
        };
      }
    };
  };
}
export function live(hasConfigRDict) {
  return Iris_Effect_Build.sharedKeyed(databaseKey)(/* @__PURE__ */ Control_Bind.bind(Iris_Effect_Build.bindBuild)(Iris_Effect_Build.resource(/* @__PURE__ */ connect(hasConfigRDict))((composeArgument) => {
    const effArgument = /* @__PURE__ */ close(composeArgument);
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
  }))((database) => /* @__PURE__ */ Control_Bind.discard(Control_Bind.discardUnit)(Iris_Effect_Build.bindBuild)(Iris_Effect_Build.liftEffect(initialize(database)))(($unit) => /* @__PURE__ */ Control_Applicative.pure(Iris_Effect_Build.applicativeBuild)({ database }))));
}
const open = $foreign["open"];
const initialize = $foreign["initialize"];
const close = $foreign["close"];
export const markPaid = $foreign["markPaid"];
export const isPaid = $foreign["isPaid"];
const databaseKey = /* @__PURE__ */ Iris_Unique.unique(/* @__PURE__ */ $runtime.unique());
