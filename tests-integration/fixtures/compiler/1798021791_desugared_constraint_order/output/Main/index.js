import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
export const Three = ($value0) => ($value1) => ($value2) => ({
  tag: "Three",
  _1: $value0,
  _2: $value1,
  _3: $value2
});
export function one(dictionary) {
  return dictionary.one;
}
export function tell(dictionary) {
  return dictionary.tell;
}
export function mark(dictionary) {
  return dictionary.mark;
}
export function bindFirst(bindMDict) {
  return (applicativeMDict) => {
    return (tellMDict) => {
      return /* @__PURE__ */ Control_Bind.bind(bindMDict)(/* @__PURE__ */ Control_Applicative.pure(applicativeMDict)(1 | 0))((x) => /* @__PURE__ */ tell(tellMDict)(x));
    };
  };
}
export function discardFirst(bindFDict) {
  return (tellFDict) => {
    return (oneFDict) => {
      return /* @__PURE__ */ Control_Bind.discard(Control_Bind.discardUnit)(bindFDict)(/* @__PURE__ */ tell(tellFDict)(1 | 0))(($unit) => /* @__PURE__ */ one(oneFDict));
    };
  };
}
export function discardAny(discardADict) {
  return (bindFDict) => {
    return (first) => (second) => /* @__PURE__ */ Control_Bind.discard(discardADict)(bindFDict)(first)(($a) => second);
  };
}
export function applyFirst(applyFDict) {
  return (oneFDict) => {
    return (tellFDict) => {
      return /* @__PURE__ */ Control_Apply.apply(applyFDict)(/* @__PURE__ */ Data_Functor.map(/* @__PURE__ */ applyFDict.Functor0())((x) => ($unit) => x)(/* @__PURE__ */ one(oneFDict)))(/* @__PURE__ */ tell(tellFDict)(1 | 0));
    };
  };
}
export function pureFirst(applicativeFDict) {
  return (markADict) => {
    return (a) => {
      const x = /* @__PURE__ */ mark(markADict)(a);
      return /* @__PURE__ */ Control_Applicative.pure(applicativeFDict)(x);
    };
  };
}
export function mapFirst(functorFDict) {
  return (markADict) => {
    return (oneFDict) => {
      return (a) => {
        return /* @__PURE__ */ Data_Functor.map(functorFDict)((y) => {
          const x = /* @__PURE__ */ mark(markADict)(a);
          return y;
        })(/* @__PURE__ */ one(oneFDict));
      };
    };
  };
}
export function outermostApplyFirst(markCDict) {
  return (applyFDict) => {
    return (markBDict) => {
      return (first) => {
        return (second) => {
          return (third) => {
            const apply = (markADict) => {
              return (applyFDict$1) => {
                return /* @__PURE__ */ Control_Apply.apply(applyFDict$1);
              };
            };
            return /* @__PURE__ */ apply(markCDict)(applyFDict)(/* @__PURE__ */ apply(markBDict)(applyFDict)(/* @__PURE__ */ Data_Functor.map(/* @__PURE__ */ applyFDict.Functor0())((x) => (y) => (z) => ({
              tag: "Three",
              _1: x,
              _2: y,
              _3: z
            }))(first))(second))(third);
          };
        };
      };
    };
  };
}
