import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Iris_Effect_Build from "../Iris.Effect.Build/index.js";
import * as $foreign from "./foreign.js";
import * as $runtime from "../runtime.js";
const open = $foreign["open"];
const connect = /* @__PURE__ */ Control_Bind.bind(Iris_Effect_Build.bindBuild)(Iris_Effect_Build.liftEffect(open))((database) => /* @__PURE__ */ Control_Applicative.pure(Iris_Effect_Build.applicativeBuild)({ database }));
export const live = /* @__PURE__ */ Iris_Effect_Build.shared(/* @__PURE__ */ $runtime.unique())(connect);
export const replica = /* @__PURE__ */ Iris_Effect_Build.shared(/* @__PURE__ */ $runtime.unique())(connect);
