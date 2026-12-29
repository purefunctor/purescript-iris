import * as $runtime from "../runtime.js";
import * as Data_Generic_Rep from "../Data.Generic.Rep/index.js";
export const MyUnit = "MyUnit";
export const Identity = ($value0) => ({
  tag: "Identity",
  _1: $value0
});
export const Left = ($value0) => ({
  tag: "Left",
  _1: $value0
});
export const Right = ($value0) => ({
  tag: "Right",
  _1: $value0
});
export const Tuple = ($value0) => ($value1) => ({
  tag: "Tuple",
  _1: $value0,
  _2: $value1
});
export const Proxy = "Proxy";
export function getVoid(genericVoidRepDict) {
  return "Proxy";
}
export function getMyUnit(genericMyUnitRepDict) {
  return "Proxy";
}
export function getIdentity(genericIdentityARepDict) {
  return "Proxy";
}
export function getEither(genericEitherABRepDict) {
  return "Proxy";
}
export function getTuple(genericTupleABRepDict) {
  return "Proxy";
}
export function getWrapper(genericWrapperARepDict) {
  return "Proxy";
}
export const genericVoidNoConstructors = {
  to: (value) => /* @__PURE__ */ Data_Generic_Rep.to(genericVoidNoConstructors)(value),
  from: (value$1) => /* @__PURE__ */ Data_Generic_Rep.from(genericVoidNoConstructors)(value$1)
};
export const genericMyUnitConstructorNoArguments = /* @__PURE__ */ (() => {
  return {
    to: (representation) => {
      if (representation === "NoArguments") {
        return "MyUnit";
      }
      throw $runtime.patternFailure();
    },
    from: (value) => {
      if (value === "MyUnit") {
        return "NoArguments";
      }
      throw $runtime.patternFailure();
    }
  };
})();
export const genericIdentityConstructorArgument = /* @__PURE__ */ (() => {
  return {
    to: (representation) => ({
      tag: "Identity",
      _1: representation
    }),
    from: (value) => {
      if (value.tag === "Identity") {
        return value._1;
      }
      throw $runtime.patternFailure();
    }
  };
})();
export const genericEitherSumConstructorArgumentConstructorArgument = /* @__PURE__ */ (() => {
  return {
    to: (representation) => {
      if (representation.tag === "Inl") {
        return {
          tag: "Left",
          _1: representation._1
        };
      }
      if (representation.tag === "Inr") {
        return {
          tag: "Right",
          _1: representation._1
        };
      }
      throw $runtime.patternFailure();
    },
    from: (value) => {
      if (value.tag === "Left") {
        return {
          tag: "Inl",
          _1: value._1
        };
      }
      if (value.tag === "Right") {
        return {
          tag: "Inr",
          _1: value._1
        };
      }
      throw $runtime.patternFailure();
    }
  };
})();
export const genericTupleConstructorProductArgumentArgument = /* @__PURE__ */ (() => {
  return {
    to: (representation) => {
      if (representation.tag === "Product") {
        return {
          tag: "Tuple",
          _1: representation._1,
          _2: representation._2
        };
      }
      throw $runtime.patternFailure();
    },
    from: (value) => {
      if (value.tag === "Tuple") {
        return {
          tag: "Product",
          _1: value._1,
          _2: value._2
        };
      }
      throw $runtime.patternFailure();
    }
  };
})();
export const genericWrapperConstructorArgument = {
  to: (representation) => representation,
  from: (value) => value
};
export const forceSolve = {
  getVoid: "Proxy",
  getMyUnit: "Proxy",
  getIdentity: "Proxy",
  getEither: "Proxy",
  getTuple: "Proxy",
  getWrapper: "Proxy"
};
