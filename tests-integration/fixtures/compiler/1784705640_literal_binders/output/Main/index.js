import * as $runtime from "../runtime.js";
export function integer($int) {
  return ($a) => {
    if ($int === (-1 | 0)) {
      return $a;
    }
    return $a;
  };
}
export function number($number) {
  return ($a) => {
    if ($number === -1.5) {
      return $a;
    }
    return $a;
  };
}
export function string($string) {
  return ($a) => {
    if ($string === "life") {
      return $a;
    }
    return $a;
  };
}
export function character($char) {
  return ($a) => {
    if ($char === "a") {
      return $a;
    }
    return $a;
  };
}
export function boolean($boolean) {
  return ($a) => {
    if ($boolean === true) {
      return $a;
    }
    if ($boolean === false) {
      return $a;
    }
    throw $runtime.patternFailure();
  };
}
