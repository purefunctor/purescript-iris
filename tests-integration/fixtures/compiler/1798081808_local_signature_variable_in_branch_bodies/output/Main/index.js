import * as Data_Function from "../Data.Function/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
export function branch(flag) {
  if (flag) {
    return Data_Maybe.Just;
  } else {
    const fallback = Data_Function.const("Nothing");
    return (value) => fallback(value);
  }
}
export function nestedBranch(flag) {
  return (other) => {
    if (flag) {
      return Data_Maybe.Just;
    } else {
      if (other) {
        return Data_Maybe.Just;
      } else {
        const fallback = Data_Function.const("Nothing");
        return (value) => fallback(value);
      }
    }
  };
}
export function nestedCase(flag) {
  return (other) => {
    if (flag) {
      return Data_Maybe.Just;
    } else {
      if (other === true) {
        return Data_Maybe.Just;
      }
      if (other === false) {
        const fallback = Data_Function.const("Nothing");
        return (value) => fallback(value);
      }
      throw new Error("Pattern match failure");
    }
  };
}
