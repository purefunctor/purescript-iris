import "../Data.Bounded/index.js";
import * as Data_Char from "../Data.Char/index.js";
import * as Data_Enum from "../Data.Enum/index.js";
import { bottomChar as Data_Bounded_bottomChar, topChar as Data_Bounded_topChar } from "../Data.Bounded/foreign.js";
export function dynamic(read) {
  return Data_Char.toCharCode(read(3 | 0));
}
export function discard(read) {
  let $result;
  const $scrutinee = read(4 | 0);
  $result = "a";
  return Data_Char.toCharCode($result);
}
export const codes = [
  Data_Char.toCharCode(Data_Bounded_bottomChar),
  Data_Enum.fromEnum(Data_Enum.boundedEnumChar)("é"),
  Data_Char.toCharCode(""),
  Data_Char.toCharCode(Data_Bounded_topChar)
];
