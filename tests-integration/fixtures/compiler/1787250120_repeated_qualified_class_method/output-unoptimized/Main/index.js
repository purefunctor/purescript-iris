import * as $runtime from "../runtime.js";
import * as Data_Eq from "../Data.Eq/index.js";
export function compareTwice(eqADict) {
  return (left) => (right) => Data_Eq.eq(eqADict)(left)(right) ? Data_Eq.eq(eqADict)(right)(left) : false;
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
    if (eqArrayIntDictEq(left)(right)) {
      return eqArrayIntDictEq(right)(left);
    } else {
      return false;
    }
  };
}
export function compareArraysOnce(left) {
  return (right) => {
    return eqArrayIntDictEq(left)(right);
  };
}
export function compareGenericArraysTwice(eqADict) {
  return (left) => {
    return (right) => {
      const eqArrayDict = Data_Eq.eqArray(eqADict);
      if (Data_Eq.eq(eqArrayDict)(left)(right)) {
        return Data_Eq.eq(eqArrayDict)(right)(left);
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
        if (eqArrayArrayIntDictEq(nestedLeft)(nestedRight)) {
          return eqArrayArrayIntDictEq(nestedRight)(nestedLeft);
        } else {
          return eqArrayIntDictEq(left)(right);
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
            const eqArrayDict = Data_Eq.eqArray(eqADict);
            const eqArrayDict$1 = Data_Eq.eqArray(eqBDict);
            if (Data_Eq.eq(eqArrayDict)(leftA)(rightA)) {
              return Data_Eq.eq(eqArrayDict)(rightA)(leftA);
            } else {
              if (Data_Eq.eq(eqArrayDict$1)(leftB)(rightB)) {
                return Data_Eq.eq(eqArrayDict$1)(rightB)(leftB);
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
        if (eqArrayIntDictEq(leftInt)(rightInt)) {
          return eqArrayIntDictEq(rightInt)(leftInt);
        } else {
          if (eqArrayBooleanDictEq(leftBoolean)(rightBoolean)) {
            return eqArrayBooleanDictEq(rightBoolean)(leftBoolean);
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
    if (eqArrayIntDictEq(left)(right)) {
      if (eqArrayIntDictEq(right)(left)) {
        return eqArrayIntDictEq(left)(right);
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
    if (eqArrayArrayIntDictEq(left)(right)) {
      return eqArrayArrayIntDictEq(right)(left);
    } else {
      return false;
    }
  };
}
export function compareSuperclassArraysTwice(orderedADict) {
  return (left) => {
    return (right) => {
      const eqArrayDict = Data_Eq.eqArray(orderedADict.Eq0());
      if (Data_Eq.eq(eqArrayDict)(left)(right)) {
        return Data_Eq.eq(eqArrayDict)(right)(left);
      } else {
        return false;
      }
    };
  };
}
export function compareSuperclassTwice(orderedADict) {
  return (left) => {
    return (right) => {
      const Eq0Dict = orderedADict.Eq0();
      if (Data_Eq.eq(Eq0Dict)(left)(right)) {
        return Data_Eq.eq(Eq0Dict)(right)(left);
      } else {
        return false;
      }
    };
  };
}
export function lambdaScope(left) {
  return (right) => {
    if (eqArrayIntDictEq(left)(right)) {
      return ((lambdaLeft) => (lambdaRight) => eqArrayIntDictEq(lambdaLeft)(lambdaRight) ? eqArrayIntDictEq(lambdaRight)(lambdaLeft) : false)(left)(right);
    } else {
      return false;
    }
  };
}
export function whereIsolation(left) {
  return (right) => {
    const helper = (helperLeft) => {
      return (helperRight) => {
        return eqArrayIntDictEq(helperLeft)(helperRight);
      };
    };
    if (helper(left)(right)) {
      return eqArrayIntDictEq(left)(right);
    } else {
      return false;
    }
  };
}
export function equationScope($boolean) {
  return ($array) => {
    return ($array$1) => {
      if ($boolean === true) {
        const left = $array;
        const right = $array$1;
        return eqArrayIntDictEq(left)(right);
      }
      if ($boolean === false) {
        const left$1 = $array;
        const right$1 = $array$1;
        return eqArrayIntDictEq(right$1)(left$1);
      }
      throw $runtime.patternFailure();
    };
  };
}
export function compareRecursiveTwice(left) {
  return (right) => {
    if (Data_Eq.eq(eqRecursive)(left)(right)) {
      return Data_Eq.eq(eqRecursive)(right)(left);
    } else {
      return false;
    }
  };
}
const eqArrayIntDict = /* @__PURE__ */ Data_Eq.eqArray(Data_Eq.eqInt);
const eqArrayBooleanDict = /* @__PURE__ */ Data_Eq.eqArray(Data_Eq.eqBoolean);
const eqArrayIntDictEq = /* @__PURE__ */ Data_Eq.eq(eqArrayIntDict);
const eqArrayArrayIntDict = /* @__PURE__ */ Data_Eq.eqArray(eqArrayIntDict);
const eqArrayBooleanDictEq = /* @__PURE__ */ Data_Eq.eq(eqArrayBooleanDict);
const eqArrayArrayIntDictEq = /* @__PURE__ */ Data_Eq.eq(eqArrayArrayIntDict);
export const firstComparison = (1 | 0) === (2 | 0);
export const secondComparison = (3 | 0) === (4 | 0);
export const eqRecursive = { eq: (left) => (right) => Data_Eq.eq(eqRecursive)(left)(right) };
