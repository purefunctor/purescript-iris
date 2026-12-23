export const Phantom = "Phantom";
export const taggedTypeInt = {};
export const eqAliased = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      if (left === "Phantom" && right === "Phantom") {
        return true;
      }
      throw new Error("Pattern match failure");
    };
  } };
})();
export const newtypeWrapperRecordLabelled = { Coercible0: () => ({}) };
export const taggedTypeLabelledCount = taggedTypeInt;
