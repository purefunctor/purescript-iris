import "../Data.Bounded/index.js";
import "../Data.Char/index.js";
import "../Data.Enum/index.js";
import { toCharCode as Data_Enum_toCharCode } from "../Data.Enum/foreign.js";
export function dynamic(read) {
  return Data_Enum_toCharCode(read(3 | 0));
}
export function discard(read) {
  let $result;
  const $scrutinee = read(4 | 0);
  $result = "a";
  return Data_Enum_toCharCode($result);
}
export const codes = [
  0 | 0,
  233 | 0,
  57344 | 0,
  65535 | 0
];
