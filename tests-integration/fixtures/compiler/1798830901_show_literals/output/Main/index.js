import * as Data_Show from "../Data.Show/index.js";
import * as Opaque from "../Opaque/index.js";
import { showArrayImpl as Data_Show_showArrayImpl, showCharImpl as Data_Show_showCharImpl, showIntImpl as Data_Show_showIntImpl, showNumberImpl as Data_Show_showNumberImpl, showStringImpl as Data_Show_showStringImpl } from "../Data.Show/foreign.js";
export function dynamic(read) {
  return Data_Show_showArrayImpl(Data_Show_showIntImpl)([
    read(3 | 0),
    2 | 0,
    read(5 | 0)
  ]);
}
export function discard(read) {
  let $result;
  const $scrutinee = read(9 | 0);
  $result = 4 | 0;
  return Data_Show_showIntImpl($result);
}
export const showLabel = { show: (n) => "#" + Data_Show_showIntImpl(n) };
export const rendered = [
  Data_Show_showIntImpl(42 | 0),
  Data_Show_showNumberImpl(42),
  Data_Show_showNumberImpl(1.25),
  Data_Show_showCharImpl("π"),
  Data_Show_showStringImpl("hi"),
  Data_Show_showStringImpl("3"),
  Data_Show_showArrayImpl(Data_Show_showStringImpl)(["one", "two"]),
  Data_Show.show(Data_Show.showArray(showLabel))([7 | 0, 8 | 0]),
  Opaque.opaque
];
