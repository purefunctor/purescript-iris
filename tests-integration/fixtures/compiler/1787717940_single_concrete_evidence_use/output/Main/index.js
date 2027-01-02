import "../Data.Eq/index.js";
import { eqArrayImpl as Data_Eq_eqArrayImpl } from "../Data.Eq/foreign.js";
export function compareArraysOnce(left) {
  return (right) => {
    return Data_Eq_eqArrayImpl((left$1) => (right$1) => left$1 === right$1)(left)(right);
  };
}
