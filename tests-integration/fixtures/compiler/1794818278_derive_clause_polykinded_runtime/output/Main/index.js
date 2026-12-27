import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import "../Data.Foldable/index.js";
import "../Data.Functor/index.js";
import "../Data.Functor.Contravariant/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Ordering from "../Data.Ordering/index.js";
import "../Data.Ring/index.js";
import * as Data_Traversable from "../Data.Traversable/index.js";
import * as $runtime from "../runtime.js";
const $Phantom = ($value0) => ({
  tag: "Phantom",
  _1: $value0
});
export const Phantom = ($value0) => ({
  tag: "Phantom",
  _1: $value0
});
export const eqPhantom = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      if (left.tag === "Phantom" && right.tag === "Phantom") {
        const { _1: left0 } = left;
        const { _1: right0 } = right;
        return left0 === right0;
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const eq1PhantomType = { eq1: (eqADict) => /* @__PURE__ */ Data_Eq.eq(eqPhantom) };
export const ordPhantom = /* @__PURE__ */ (() => {
  return {
    Eq0: () => eqPhantom,
    compare: (left) => {
      return (right) => {
        if (left.tag === "Phantom" && right.tag === "Phantom") {
          const { _1: left0 } = left;
          const { _1: right0 } = right;
          const $scrutinee = /* @__PURE__ */ Data_Ord.compare(Data_Ord.ordInt)(left0)(right0);
          if ($scrutinee === "EQ") {
            return "EQ";
          }
          const ordering = $scrutinee;
          return ordering;
        }
        throw $runtime.patternFailure();
      };
    }
  };
})();
export const ord1PhantomType = {
  Eq10: () => eq1PhantomType,
  compare1: (ordADict) => /* @__PURE__ */ Data_Ord.compare(ordPhantom)
};
export const functorPhantomType = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (value) => {
      if (value.tag === "Phantom") {
        const { _1: field0 } = value;
        return /* @__PURE__ */ $Phantom(field0);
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
            return /* @__PURE__ */ Data_Monoid.mempty(monoidMDict);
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
            const { _1: field0 } = value;
            return /* @__PURE__ */ Control_Applicative.pure(applicativeMDict)(/* @__PURE__ */ $Phantom(field0));
          }
          throw $runtime.patternFailure();
        };
      };
    },
    sequence: (applicativeMDict$1) => (value$1) => /* @__PURE__ */ Data_Traversable.traverse(traversablePhantomType)(applicativeMDict$1)((effect0) => effect0)(value$1)
  };
})();
export const contravariantPhantomType = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "Phantom") {
        const { _1: field0 } = value;
        return /* @__PURE__ */ $Phantom(field0);
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const mapped = 13 | 0;
export const folded = 17 | 0;
export const traversed = (() => {
  const $scrutinee = /* @__PURE__ */ Control_Applicative.pure(Data_Maybe.applicativeMaybe)(/* @__PURE__ */ $Phantom(13 | 0));
  if ($scrutinee.tag === "Just" && $scrutinee._1.tag === "Phantom") {
    const { _1: n } = $scrutinee._1;
    return n;
  }
  if ($scrutinee === "Nothing") {
    return 0 | 0;
  }
  throw $runtime.patternFailure();
})();
export const contramapped = 13 | 0;
export const equal = false;
export const ordered = /* @__PURE__ */ Data_Eq.eq(Data_Ordering.eqOrdering)(/* @__PURE__ */ Data_Ord.compare1(ord1PhantomType)(Data_Ord.ordInt)(/* @__PURE__ */ $Phantom(13 | 0))(/* @__PURE__ */ $Phantom(14 | 0)))("LT");
