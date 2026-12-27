import * as Data_Reflectable from "../Data.Reflectable/index.js";
export const symbol = "iris";
export const reflectedString = /* @__PURE__ */ Data_Reflectable.reflectType({ reflectType: ($proxy) => "reflected" })("Proxy");
export const reflectedInteger = /* @__PURE__ */ Data_Reflectable.reflectType({ reflectType: ($proxy) => 42 | 0 })("Proxy");
export const reflectedTrue = /* @__PURE__ */ Data_Reflectable.reflectType({ reflectType: ($proxy) => true })("Proxy");
export const reflectedFalse = /* @__PURE__ */ Data_Reflectable.reflectType({ reflectType: ($proxy) => false })("Proxy");
export const reflectedLess = /* @__PURE__ */ Data_Reflectable.reflectType({ reflectType: ($proxy) => "LT" })("Proxy");
export const reflectedEqual = /* @__PURE__ */ Data_Reflectable.reflectType({ reflectType: ($proxy) => "EQ" })("Proxy");
export const reflectedGreater = /* @__PURE__ */ Data_Reflectable.reflectType({ reflectType: ($proxy) => "GT" })("Proxy");
