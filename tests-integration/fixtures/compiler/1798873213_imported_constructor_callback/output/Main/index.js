import * as Chain from "../Chain/index.js";
import * as Data_Identity from "../Data.Identity/index.js";
export const rewrite = /* @__PURE__ */ Chain.visit(Data_Identity.monadIdentity);
