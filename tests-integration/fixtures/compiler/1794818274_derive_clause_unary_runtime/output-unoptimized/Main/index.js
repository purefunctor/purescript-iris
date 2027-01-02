import * as $runtime from "../runtime.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Ordering from "../Data.Ordering/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Traversable from "../Data.Traversable/index.js";
export const Nil = "Nil";
export const Cons = ($value0) => ($value1) => ({
  tag: "Cons",
  _1: $value0,
  _2: $value1
});
export function eqList(eqADict) {
  return { eq: (left) => {
    return (right) => {
      if (left === "Nil" && right === "Nil") {
        return true;
      }
      if (left.tag === "Cons" && right.tag === "Cons") {
        if (Data_Eq.eq(eqADict)(left._1)(right._1)) {
          if (Data_Eq.eq(eqList(eqADict))(left._2)(right._2)) {
            return true;
          } else {
            return false;
          }
        } else {
          return false;
        }
      }
      return false;
    };
  } };
}
export function ordList(ordADict) {
  return {
    Eq0: () => eqList(ordADict.Eq0()),
    compare: (left) => {
      return (right) => {
        if (left === "Nil" && right === "Nil") {
          return "EQ";
        }
        if (left === "Nil") {
          return "LT";
        }
        if (right === "Nil") {
          return "GT";
        }
        if (left.tag === "Cons" && right.tag === "Cons") {
          const $scrutinee = Data_Ord.compare(ordADict)(left._1)(right._1);
          if ($scrutinee === "EQ") {
            const $scrutinee$1 = Data_Ord.compare(ordList(ordADict))(left._2)(right._2);
            if ($scrutinee$1 === "EQ") {
              return "EQ";
            }
            const ordering = $scrutinee$1;
            return ordering;
          }
          const ordering$1 = $scrutinee;
          return ordering$1;
        }
        throw $runtime.patternFailure();
      };
    }
  };
}
export const functorList = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (value) => {
      if (value === "Nil") {
        return "Nil";
      }
      if (value.tag === "Cons") {
        return {
          tag: "Cons",
          _1: $function(value._1),
          _2: Data_Functor.map(functorList)((element) => $function(element))(value._2)
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const foldableList = /* @__PURE__ */ (() => {
  return {
    foldr: ($function) => {
      return (accumulator) => {
        return (value) => {
          if (value === "Nil") {
            return accumulator;
          }
          if (value.tag === "Cons") {
            return $function(value._1)(Data_Foldable.foldr(foldableList)((element) => (accumulator$1) => $function(element)(accumulator$1))(accumulator)(value._2));
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldl: ($function$1) => {
      return (accumulator$2) => {
        return (value$1) => {
          if (value$1 === "Nil") {
            return accumulator$2;
          }
          if (value$1.tag === "Cons") {
            return Data_Foldable.foldl(foldableList)((accumulator$3) => (element$1) => $function$1(accumulator$3)(element$1))($function$1(accumulator$2)(value$1._1))(value$1._2);
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldMap: (monoidMDict) => {
      return ($function$2) => {
        return (value$2) => {
          if (value$2 === "Nil") {
            return Data_Monoid.mempty(monoidMDict);
          }
          if (value$2.tag === "Cons") {
            return Data_Semigroup.append(monoidMDict.Semigroup0())($function$2(value$2._1))(Data_Foldable.foldMap(foldableList)(monoidMDict)((element$2) => $function$2(element$2))(value$2._2));
          }
          throw $runtime.patternFailure();
        };
      };
    }
  };
})();
export const traversableList = /* @__PURE__ */ (() => {
  return {
    Functor0: () => functorList,
    Foldable1: () => foldableList,
    traverse: (applicativeMDict) => {
      return ($function) => {
        return (value) => {
          const Apply0Dict = applicativeMDict.Apply0();
          if (value === "Nil") {
            return Control_Applicative.pure(applicativeMDict)("Nil");
          }
          if (value.tag === "Cons") {
            return Control_Apply.apply(Apply0Dict)(Data_Functor.map(Apply0Dict.Functor0())((field0Result) => (field1Result) => ({
              tag: "Cons",
              _1: field0Result,
              _2: field1Result
            }))($function(value._1)))(Data_Traversable.traverse(traversableList)(applicativeMDict)((element) => $function(element))(value._2));
          }
          throw $runtime.patternFailure();
        };
      };
    },
    sequence: (applicativeMDict$1) => (value$1) => Data_Traversable.traverse(traversableList)(applicativeMDict$1)((effect0) => effect0)(value$1)
  };
})();
export const eq1List = { eq1: (eqADict) => Data_Eq.eq(eqList(eqADict)) };
export const ord1List = {
  Eq10: () => eq1List,
  compare1: (ordADict) => Data_Ord.compare(ordList(ordADict))
};
export const mapped = Data_Eq.eq(eqList(Data_Eq.eqInt))(Data_Functor.map(functorList)((section82) => section82 + (4 | 0) | 0)({
  tag: "Cons",
  _1: 3 | 0,
  _2: {
    tag: "Cons",
    _1: 8 | 0,
    _2: "Nil"
  }
}))({
  tag: "Cons",
  _1: 7 | 0,
  _2: {
    tag: "Cons",
    _1: 12 | 0,
    _2: "Nil"
  }
});
export const folded = Data_Foldable.foldMap(foldableList)(Data_Monoid.monoidString)(/* @__PURE__ */ Data_Show.show(Data_Show.showInt))({
  tag: "Cons",
  _1: 3 | 0,
  _2: {
    tag: "Cons",
    _1: 8 | 0,
    _2: "Nil"
  }
});
export const traversed = Data_Eq.eq(Data_Maybe.eqMaybe(eqList(Data_Eq.eqInt)))(Data_Traversable.traverse(traversableList)(Data_Maybe.applicativeMaybe)((value) => value < (5 | 0) ? {
  tag: "Just",
  _1: value + (1 | 0) | 0
} : "Nothing")({
  tag: "Cons",
  _1: 1 | 0,
  _2: {
    tag: "Cons",
    _1: 3 | 0,
    _2: "Nil"
  }
}))({
  tag: "Just",
  _1: {
    tag: "Cons",
    _1: 2 | 0,
    _2: {
      tag: "Cons",
      _1: 4 | 0,
      _2: "Nil"
    }
  }
});
export const rejected = Data_Eq.eq(Data_Maybe.eqMaybe(eqList(Data_Eq.eqInt)))(Data_Traversable.traverse(traversableList)(Data_Maybe.applicativeMaybe)((value) => value < (5 | 0) ? {
  tag: "Just",
  _1: value
} : "Nothing")({
  tag: "Cons",
  _1: 1 | 0,
  _2: {
    tag: "Cons",
    _1: 8 | 0,
    _2: "Nil"
  }
}))("Nothing");
export const equal = Data_Eq.eq1(eq1List)(Data_Eq.eqInt)({
  tag: "Cons",
  _1: 1 | 0,
  _2: "Nil"
})({
  tag: "Cons",
  _1: 1 | 0,
  _2: "Nil"
});
export const unequal = Data_Eq.eq1(eq1List)(Data_Eq.eqInt)({
  tag: "Cons",
  _1: 1 | 0,
  _2: "Nil"
})({
  tag: "Cons",
  _1: 2 | 0,
  _2: "Nil"
});
export const ordered = Data_Eq.eq(Data_Ordering.eqOrdering)(Data_Ord.compare1(ord1List)(Data_Ord.ordInt)({
  tag: "Cons",
  _1: 1 | 0,
  _2: "Nil"
})({
  tag: "Cons",
  _1: 2 | 0,
  _2: "Nil"
}))("LT");
