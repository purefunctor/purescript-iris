import * as Data_Generic_Rep from "../Data.Generic.Rep/index.js";
import * as $runtime from "../runtime.js";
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
const $lazy_genericVoidNoConstructors = $runtime.binding("genericVoidNoConstructors", () => {
  return {
    to: (value) => /* @__PURE__ */ Data_Generic_Rep.to($lazy_genericVoidNoConstructors())(value),
    from: (value$1) => /* @__PURE__ */ Data_Generic_Rep.from($lazy_genericVoidNoConstructors())(value$1)
  };
});
export const genericVoidNoConstructors = $lazy_genericVoidNoConstructors();
export const genericMyUnitConstructorNoArguments = /* @__PURE__ */ (() => {
  return {
    to: (representation) => {
      if (representation === "NoArguments") {
        return "MyUnit";
      }
      $runtime.fail();
    },
    from: (value) => {
      if (value === "MyUnit") {
        return "NoArguments";
      }
      $runtime.fail();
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
        const { _1: field0 } = value;
        return field0;
      }
      $runtime.fail();
    }
  };
})();
export const genericEitherSumConstructorArgumentConstructorArgument = /* @__PURE__ */ (() => {
  return {
    to: (representation) => {
      if (representation.tag === "Inl") {
        const { _1: field0 } = representation;
        return {
          tag: "Left",
          _1: field0
        };
      }
      if (representation.tag === "Inr") {
        const { _1: field0$1 } = representation;
        return {
          tag: "Right",
          _1: field0$1
        };
      }
      $runtime.fail();
    },
    from: (value) => {
      if (value.tag === "Left") {
        const { _1: field0$2 } = value;
        return {
          tag: "Inl",
          _1: field0$2
        };
      }
      if (value.tag === "Right") {
        const { _1: field0$3 } = value;
        return {
          tag: "Inr",
          _1: field0$3
        };
      }
      $runtime.fail();
    }
  };
})();
export const genericTupleConstructorProductArgumentArgument = /* @__PURE__ */ (() => {
  return {
    to: (representation) => {
      if (representation.tag === "Product") {
        const { _1: field0, _2: field1 } = representation;
        return {
          tag: "Tuple",
          _1: field0,
          _2: field1
        };
      }
      $runtime.fail();
    },
    from: (value) => {
      if (value.tag === "Tuple") {
        const { _1: field0$1, _2: field1$1 } = value;
        return {
          tag: "Product",
          _1: field0$1,
          _2: field1$1
        };
      }
      $runtime.fail();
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
