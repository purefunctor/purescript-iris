import * as $runtime from "../runtime.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import "../Data.Foldable/index.js";
import "../Data.Functor/index.js";
import "../Data.Functor.Contravariant/index.js";
import "../Data.Maybe/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import "../Data.Ordering/index.js";
import "../Data.Ring/index.js";
import "../Data.Traversable/index.js";
export const Phantom = ($value0) => ({
  tag: "Phantom",
  _1: $value0
});
export const eqPhantom = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      if (left.tag === "Phantom" && right.tag === "Phantom") {
        return left._1 === right._1;
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const eq1PhantomType = { eq1: (eqADict) => Data_Eq.eq(eqPhantom) };
export const ordPhantom = /* @__PURE__ */ (() => {
  return {
    Eq0: () => eqPhantom,
    compare: (left) => {
      return (right) => {
        if (left.tag === "Phantom" && right.tag === "Phantom") {
          return Data_Ord.compare(Data_Ord.ordInt)(left._1)(right._1);
        }
        throw $runtime.patternFailure();
      };
    }
  };
})();
export const ord1PhantomType = {
  Eq10: () => eq1PhantomType,
  compare1: (ordADict) => Data_Ord.compare(ordPhantom)
};
export const functorPhantomType = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (value) => {
      if (value.tag === "Phantom") {
        return {
          tag: "Phantom",
          _1: value._1
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const foldablePhantomType = /* @__PURE__ */ (() => {
  return {
    foldr: ($function) => {
      return (accumulator) => {
        return (value) => {
          if (value.tag === "Phantom") {
            const { _1: field0 } = value;
            return accumulator;
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldl: ($function$1) => {
      return (accumulator$1) => {
        return (value$1) => {
          if (value$1.tag === "Phantom") {
            const { _1: field0$1 } = value$1;
            return accumulator$1;
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldMap: (monoidMDict) => {
      return ($function$2) => {
        return (value$2) => {
          if (value$2.tag === "Phantom") {
            const { _1: field0$2 } = value$2;
            return Data_Monoid.mempty(monoidMDict);
          }
          throw $runtime.patternFailure();
        };
      };
    }
  };
})();
export const traversablePhantomType = /* @__PURE__ */ (() => {
  return {
    Functor0: () => functorPhantomType,
    Foldable1: () => foldablePhantomType,
    traverse: (applicativeMDict) => {
      return ($function) => {
        return (value) => {
          if (value.tag === "Phantom") {
            return Control_Applicative.pure(applicativeMDict)({
              tag: "Phantom",
              _1: value._1
            });
          }
          throw $runtime.patternFailure();
        };
      };
    },
    sequence: (applicativeMDict$1) => {
      return (value$1) => {
        if (value$1.tag === "Phantom") {
          return Control_Applicative.pure(applicativeMDict$1)({
            tag: "Phantom",
            _1: value$1._1
          });
        }
        throw $runtime.patternFailure();
      };
    }
  };
})();
export const contravariantPhantomType = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "Phantom") {
        return {
          tag: "Phantom",
          _1: value._1
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const mapped = 13 | 0;
export const folded = 17 | 0;
export const traversed = 13 | 0;
export const contramapped = 13 | 0;
export const equal = false;
export const ordered = (() => {
  const $scrutinee = Data_Ord.compare(Data_Ord.ordInt)(13 | 0)(14 | 0);
  if ($scrutinee === "LT") {
    return true;
  }
  return false;
})();
