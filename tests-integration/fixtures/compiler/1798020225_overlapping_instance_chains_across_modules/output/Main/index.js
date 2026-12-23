import * as Class from "../Class/index.js";
import * as First from "../First/index.js";
import * as Second from "../Second/index.js";
const kAStringDictK = /* @__PURE__ */ Class.k(First.kA);
export const onlyFirst = /* @__PURE__ */ Class.k(First.kAInt)("A")(1 | 0);
export const onlyFirstElse = /* @__PURE__ */ kAStringDictK("A")("");
export const onlySecond = /* @__PURE__ */ Class.k(Second.kIntB)(1 | 0)("B");
export const both = /* @__PURE__ */ kAStringDictK("A")("B");
