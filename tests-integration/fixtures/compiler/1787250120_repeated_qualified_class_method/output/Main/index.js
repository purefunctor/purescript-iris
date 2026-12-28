import * as $runtime from "../runtime.js";
import * as Data_Eq from "../Data.Eq/index.js";
import { eqArrayImpl as Data_Eq_eqArrayImpl } from "../Data.Eq/foreign.js";
export function compareTwice(eqADict) {
  return (left) => (right) => /* @__PURE__ */ Data_Eq.eq(eqADict)(left)(right) ? /* @__PURE__ */ Data_Eq.eq(eqADict)(right)(left) : false;
}
export function compareIntsTwice(left) {
  return (right) => {
    if (left === right) {
      return right === left;
    } else {
      return false;
    }
  };
}
export function compareArraysTwice(left) {
  return (right) => {
    if (/* @__PURE__ */ eqArrayIntDictEq(left)(right)) {
      return /* @__PURE__ */ eqArrayIntDictEq(right)(left);
    } else {
      return false;
    }
  };
}
export function compareArraysOnce(left) {
  return (right) => {
    return /* @__PURE__ */ eqArrayIntDictEq(left)(right);
  };
}
export function compareGenericArraysTwice(eqADict) {
  return (left) => {
    return (right) => {
      const eq = Data_Eq_eqArrayImpl(/* @__PURE__ */ Data_Eq.eq(eqADict));
      if (/* @__PURE__ */ eq(left)(right)) {
        return /* @__PURE__ */ eq(right)(left);
      } else {
        return false;
      }
    };
  };
}
export function compareNestedArraysTwice(left) {
  return (right) => {
    return (nestedLeft) => {
      return (nestedRight) => {
        if (/* @__PURE__ */ eqArrayArrayIntDictEq(nestedLeft)(nestedRight)) {
          return /* @__PURE__ */ eqArrayArrayIntDictEq(nestedRight)(nestedLeft);
        } else {
          return /* @__PURE__ */ eqArrayIntDictEq(left)(right);
        }
      };
    };
  };
}
export function distinctGivens(eqADict) {
  return (eqBDict) => {
    return (leftA) => {
      return (rightA) => {
        return (leftB) => {
          return (rightB) => {
            const eq = Data_Eq_eqArrayImpl(/* @__PURE__ */ Data_Eq.eq(eqADict));
            const eq$1 = Data_Eq_eqArrayImpl(/* @__PURE__ */ Data_Eq.eq(eqBDict));
            if (/* @__PURE__ */ eq(leftA)(rightA)) {
              return /* @__PURE__ */ eq(rightA)(leftA);
            } else {
              if (/* @__PURE__ */ eq$1(leftB)(rightB)) {
                return /* @__PURE__ */ eq$1(rightB)(leftB);
              } else {
                return false;
              }
            }
          };
        };
      };
    };
  };
}
export function distinctSubgoals(leftInt) {
  return (rightInt) => {
    return (leftBoolean) => {
      return (rightBoolean) => {
        if (/* @__PURE__ */ eqArrayIntDictEq(leftInt)(rightInt)) {
          return /* @__PURE__ */ eqArrayIntDictEq(rightInt)(leftInt);
        } else {
          if (/* @__PURE__ */ eqArrayBooleanDictEq(leftBoolean)(rightBoolean)) {
            return /* @__PURE__ */ eqArrayBooleanDictEq(rightBoolean)(leftBoolean);
          } else {
            return false;
          }
        }
      };
    };
  };
}
export function compareArraysThrice(left) {
  return (right) => {
    if (/* @__PURE__ */ eqArrayIntDictEq(left)(right)) {
      if (/* @__PURE__ */ eqArrayIntDictEq(right)(left)) {
        return /* @__PURE__ */ eqArrayIntDictEq(left)(right);
      } else {
        return false;
      }
    } else {
      return false;
    }
  };
}
export function compareNestedArraysWhole(left) {
  return (right) => {
    if (/* @__PURE__ */ eqArrayArrayIntDictEq(left)(right)) {
      return /* @__PURE__ */ eqArrayArrayIntDictEq(right)(left);
    } else {
      return false;
    }
  };
}
export function compareSuperclassArraysTwice(orderedADict) {
  return (left) => {
    return (right) => {
      const eq = Data_Eq_eqArrayImpl(/* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ orderedADict.Eq0()));
      if (/* @__PURE__ */ eq(left)(right)) {
        return /* @__PURE__ */ eq(right)(left);
      } else {
        return false;
      }
    };
  };
}
export function compareSuperclassTwice(orderedADict) {
  return (left) => {
    return (right) => {
      const Eq0Dict = /* @__PURE__ */ orderedADict.Eq0();
      if (/* @__PURE__ */ Data_Eq.eq(Eq0Dict)(left)(right)) {
        return /* @__PURE__ */ Data_Eq.eq(Eq0Dict)(right)(left);
      } else {
        return false;
      }
    };
  };
}
export function lambdaScope(left) {
  return (right) => {
    if (/* @__PURE__ */ eqArrayIntDictEq(left)(right)) {
      if (/* @__PURE__ */ eqArrayIntDictEq(left)(right)) {
        return /* @__PURE__ */ eqArrayIntDictEq(right)(left);
      } else {
        return false;
      }
    } else {
      return false;
    }
  };
}
export function whereIsolation(left) {
  return (right) => {
    if (/* @__PURE__ */ eqArrayIntDictEq(left)(right)) {
      return /* @__PURE__ */ eqArrayIntDictEq(left)(right);
    } else {
      return false;
    }
  };
}
export function equationScope($boolean) {
  return ($array) => {
    return ($array$1) => {
      if ($boolean === true) {
        return /* @__PURE__ */ eqArrayIntDictEq($array)($array$1);
      }
      if ($boolean === false) {
        return /* @__PURE__ */ eqArrayIntDictEq($array$1)($array);
      }
      throw $runtime.patternFailure();
    };
  };
}
export function compareRecursiveTwice(left) {
  return (right) => {
    if (/* @__PURE__ */ Data_Eq.eq($lazy_eqRecursive())(left)(right)) {
      return /* @__PURE__ */ Data_Eq.eq($lazy_eqRecursive())(right)(left);
    } else {
      return false;
    }
  };
}
const $lazy_eqRecursive = $runtime.binding("eqRecursive", () => {
  return { eq: (left) => (right) => /* @__PURE__ */ Data_Eq.eq($lazy_eqRecursive())(left)(right) };
});
const eqArrayIntDict = /* @__PURE__ */ Data_Eq.eqArray(Data_Eq.eqInt);
const eqArrayBooleanDict = /* @__PURE__ */ Data_Eq.eqArray(Data_Eq.eqBoolean);
const eqArrayIntDictEq = /* @__PURE__ */ Data_Eq.eq(eqArrayIntDict);
const eqArrayArrayIntDict = /* @__PURE__ */ Data_Eq.eqArray(eqArrayIntDict);
const eqArrayBooleanDictEq = /* @__PURE__ */ Data_Eq.eq(eqArrayBooleanDict);
const eqArrayArrayIntDictEq = /* @__PURE__ */ Data_Eq.eq(eqArrayArrayIntDict);
export const firstComparison = false;
export const secondComparison = false;
export const eqRecursive = $lazy_eqRecursive();
