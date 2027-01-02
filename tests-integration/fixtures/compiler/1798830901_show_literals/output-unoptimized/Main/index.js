import * as Data_Show from "../Data.Show/index.js";
import * as Opaque from "../Opaque/index.js";
export function dynamic(read) {
  return Data_Show.show(Data_Show.showArray(Data_Show.showInt))([
    read(3 | 0),
    2 | 0,
    read(5 | 0)
  ]);
}
export function discard(read) {
  let $result;
  const $scrutinee = read(9 | 0);
  $result = 4 | 0;
  return showIntDictShow($result);
}
const showIntDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
const showNumberDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showNumber);
const showStringDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showString);
export const showLabel = { show: (n) => "#" + showIntDictShow(n) };
export const rendered = [
  showIntDictShow(42 | 0),
  showNumberDictShow(42),
  showNumberDictShow(1.25),
  Data_Show.show(Data_Show.showChar)("π"),
  showStringDictShow("hi"),
  showStringDictShow("3"),
  Data_Show.show(Data_Show.showArray(Data_Show.showString))(["one", "two"]),
  Data_Show.show(Data_Show.showArray(showLabel))([7 | 0, 8 | 0]),
  Opaque.opaque
];
