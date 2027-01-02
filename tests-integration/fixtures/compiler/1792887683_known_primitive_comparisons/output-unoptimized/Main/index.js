import * as $runtime from "../runtime.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as $foreign from "./foreign.js";
export function booleanEqual(left) {
  return (right) => {
    return left === right;
  };
}
export function integerEqual(left) {
  return (right) => {
    return left === right;
  };
}
export function multiply(left) {
  return (right) => {
    return /* @__PURE__ */ Math.imul(left, right);
  };
}
export function groupedProduct(x) {
  return /* @__PURE__ */ Math.imul(/* @__PURE__ */ Math.imul(x, 3 | 0), 1431655765 | 0);
}
export function numberEqual(left) {
  return (right) => {
    return left === right;
  };
}
export function charNotEqual(left) {
  return (right) => {
    return left !== right;
  };
}
export function stringNotEqual(left) {
  return (right) => {
    return left !== right;
  };
}
export function booleanLessThan(left) {
  return (right) => {
    return left < right;
  };
}
export function integerLessThanOrEqual(left) {
  return (right) => {
    return left <= right;
  };
}
export function charGreaterThan(left) {
  return (right) => {
    return left > right;
  };
}
export function stringGreaterThanOrEqual(left) {
  return (right) => {
    return left >= right;
  };
}
export function numberNotEqual(left) {
  return (right) => {
    return left !== right;
  };
}
export function numberLessThan(left) {
  return (right) => {
    return left < right;
  };
}
export function numberLessThanOrEqual(left) {
  return (right) => {
    return left <= right;
  };
}
export function numberGreaterThan(left) {
  return (right) => {
    return !(left <= right);
  };
}
export function numberGreaterThanOrEqual(left) {
  return (right) => {
    return !(left < right);
  };
}
export function numberNotGreaterThan(left) {
  return (right) => {
    return !!(left <= right);
  };
}
export function numberMin(left) {
  return (right) => {
    return Data_Ord.min(Data_Ord.ordNumber)(left)(right);
  };
}
export function numberMax(left) {
  return (right) => {
    return Data_Ord.max(Data_Ord.ordNumber)(left)(right);
  };
}
export function integerBetween(low) {
  return (high) => {
    return (value) => {
      return low <= value && value < high;
    };
  };
}
export function comparisonOrder($boolean) {
  return observe("left")(1 | 0) < observe("right")(2 | 0);
}
export function comparisonCaseOrder(left) {
  return (flag) => {
    const $left = observe("left")(left);
    let $result;
    const $scrutinee = observe("flag")(flag);
    $case: {
      if ($scrutinee === true) {
        $result = observe("right")(1);
        break $case;
      }
      if ($scrutinee === false) {
        $result = observe("right")(2);
        break $case;
      }
      throw $runtime.patternFailure();
    }
    return !($left <= $result);
  };
}
export const observe = $foreign["observe"];
export const readTrace = $foreign["readTrace"];
export const products = [multiply(123456789 | 0)(987654321 | 0), multiply(2147483647 | 0)(2147483647 | 0)];
export const literalChars = [
  "𐀀" < "",
  "" < "𐀀",
  "𐀀" === "𐀀",
  "a" < "b"
];
