import * as Control_Category from "../Control.Category/index.js";
import "../Data.Either/index.js";
import "../Data.Function/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import "../Data.Tuple/index.js";
import * as Library from "../Library/index.js";
export function direct(x) {
  return (y) => {
    return ((x + (1 | 0) | 0) * (y + (2 | 0) | 0) | 0) + (x * y | 0) | 0;
  };
}
export function applied(x) {
  return (y) => {
    return (x * x | 0) + (y * y | 0) | 0;
  };
}
export function derived(x) {
  return (y) => {
    return (x * x | 0) + (y * y | 0) | 0;
  };
}
export function shared(x) {
  return /* @__PURE__ */ Library.duplicate(combineBoxIntDict)(x);
}
export function overridden(x) {
  return x + x | 0;
}
export function partial(x) {
  return /* @__PURE__ */ combineBoxIntDictCombine(x);
}
export function staged(combineADict) {
  return (x) => {
    return (y) => {
      const f = /* @__PURE__ */ Library.combine(combineADict)(x);
      return f(y);
    };
  };
}
export function throughPartial(x) {
  return (y) => {
    return (x * x | 0) + (y * y | 0) | 0;
  };
}
export function forwarded(x) {
  return (y) => {
    return /* @__PURE__ */ Library.count(x)(y);
  };
}
export function kept(x) {
  return (y) => {
    const combine = Library.combineKeep.combine;
    return (/* @__PURE__ */ combine(x))(y);
  };
}
export function withEmpty(monoidADict) {
  return (x) => /* @__PURE__ */ Data_Semigroup.append(/* @__PURE__ */ monoidADict.Semigroup0())(x)(/* @__PURE__ */ Data_Monoid.mempty(monoidADict));
}
export function emptyMember(x) {
  return x + (0 | 0) | 0;
}
export function callback(x) {
  return (r) => {
    const f = r.f;
    return f(x, ((x * x | 0) + (x * (3 | 0) | 0) | 0) + (x * (4 | 0) | 0) | 0);
  };
}
export function selected(x) {
  return (r) => {
    const f = r.f;
    return f(x, ((x * x | 0) + (x * (3 | 0) | 0) | 0) + (x * (4 | 0) | 0) | 0);
  };
}
export function select(dictionary) {
  return dictionary.select;
}
export function fromMember(x) {
  return (r) => {
    const f = r.f;
    return f(x, ((x * x | 0) + (x * (3 | 0) | 0) | 0) + (x * (4 | 0) | 0) | 0);
  };
}
export function method(r) {
  return r.has("a");
}
export function immediate(r) {
  return r.has("a");
}
export function composed(r) {
  return (f) => {
    return (x) => {
      return /* @__PURE__ */ r.has(/* @__PURE__ */ f(x));
    };
  };
}
export function nested(r) {
  return r.has("a");
}
export function chosen(r) {
  return (s) => {
    return r.has("a");
  };
}
export function unwrapped(store) {
  return (key) => {
    return store.has(key);
  };
}
export function matched(store) {
  return (key) => {
    return store.has(key);
  };
}
export function flipped(r) {
  const f = r.f;
  return f(2 | 0)(1 | 0);
}
export function uncurried(r) {
  const f = r.f;
  return f(1 | 0)(2 | 0);
}
export function run(f) {
  return (s) => {
    return f(s);
  };
}
export function chain(m) {
  return (k) => {
    return (s) => k(m(s))(s);
  };
}
export function next(dictionary) {
  return dictionary.next;
}
export function repeated(r) {
  return (n) => {
    const f = r.f;
    const g = (s) => {
      return f(s);
    };
    const $result = (s$1) => {
      const a = g(s$1);
      const f$1 = r.f;
      const $result$2 = (s$2) => f$1(a);
      const $result$1 = $result$2;
      const h = $result$1;
      return h(s$1);
    };
    return $result(n);
  };
}
export function throughEither(r) {
  return (t) => {
    return (b) => {
      return /* @__PURE__ */ r.has((() => {
        const composeInner = b ? t : /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
        return /* @__PURE__ */ composeInner(3 | 0);
      })());
    };
  };
}
const combineBoxIntDict = /* @__PURE__ */ Library.combineBox(Data_Semiring.semiringInt);
const invokeCountDictInvoke = /* @__PURE__ */ Library.invoke(Library.invokeCount);
export const functorReader = { map: (f) => (g) => (s) => f(g(s)) };
const functorReaderDictMap = /* @__PURE__ */ Data_Functor.map(functorReader);
const combineBoxIntDictCombine = /* @__PURE__ */ Library.combine(combineBoxIntDict);
export const selectHandler = { select: (r) => r.f };
export const chainReader = /* @__PURE__ */ (() => {
  return { next: (g) => {
    return (k) => {
      return (s) => {
        const $scrutinee = k(g(s));
        const h = $scrutinee;
        return h(s);
      };
    };
  } };
})();
