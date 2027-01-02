import * as Data_Bounded from "../Data.Bounded/index.js";
import * as Data_Char from "../Data.Char/index.js";
import * as Data_Enum from "../Data.Enum/index.js";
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
  Data_Char.toCharCode(/* @__PURE__ */ Data_Bounded.bottom(Data_Bounded.boundedChar)),
  Data_Enum.fromEnum(Data_Enum.boundedEnumChar)("é"),
  Data_Char.toCharCode(""),
  Data_Char.toCharCode(Data_Bounded.top(Data_Bounded.boundedChar))
];
