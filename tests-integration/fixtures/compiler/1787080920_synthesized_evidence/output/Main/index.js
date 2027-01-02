import * as Data_Reflectable from "../Data.Reflectable/index.js";
export const symbol = "iris";
export const reflectedString = Data_Reflectable.reflectType({ reflectType: ($proxy) => "reflected" })("Proxy");
export const reflectedInteger = Data_Reflectable.reflectType({ reflectType: ($proxy) => 42 | 0 })("Proxy");
export const reflectedTrue = Data_Reflectable.reflectType({ reflectType: ($proxy) => true })("Proxy");
export const reflectedFalse = Data_Reflectable.reflectType({ reflectType: ($proxy) => false })("Proxy");
export const reflectedLess = Data_Reflectable.reflectType({ reflectType: ($proxy) => "LT" })("Proxy");
export const reflectedEqual = Data_Reflectable.reflectType({ reflectType: ($proxy) => "EQ" })("Proxy");
export const reflectedGreater = Data_Reflectable.reflectType({ reflectType: ($proxy) => "GT" })("Proxy");
