import * as $runtime from "../runtime.js";
import "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
export const Red = "Red";
export const Green = "Green";
export const Blue = "Blue";
export const eqColour = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      if (left === "Red" && right === "Red") {
        return true;
      }
      if (left === "Green" && right === "Green") {
        return true;
      }
      if (left === "Blue" && right === "Blue") {
        return true;
      }
      return false;
    };
  } };
})();
export const ordColour = /* @__PURE__ */ (() => {
  return {
    Eq0: () => eqColour,
    compare: (left) => {
      return (right) => {
        if (left === "Red" && right === "Red") {
          return "EQ";
        }
        if (left === "Red") {
          return "LT";
        }
        if (right === "Red") {
          return "GT";
        }
        if (left === "Green" && right === "Green") {
          return "EQ";
        }
        if (left === "Green") {
          return "LT";
        }
        if (right === "Green") {
          return "GT";
        }
        if (left === "Blue" && right === "Blue") {
          return "EQ";
        }
        throw $runtime.patternFailure();
      };
    }
  };
})();
export const eqName = { eq: (left) => (right) => left === right };
export const ordName = {
  Eq0: () => eqName,
  compare: (left) => (right) => Data_Ord.compare(Data_Ord.ordString)(left)(right)
};
export const eqVoid = { eq: (left) => (right) => false };
export const sameColour = true;
export const sameName = (() => {
  const $scrutinee = Data_Ord.compare(Data_Ord.ordString)("Alice")("Bob");
  if ($scrutinee === "LT") {
    return true;
  }
  return false;
})();
