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
    return /* @__PURE__ */ Math.imul(x + (1 | 0) | 0, y + (2 | 0) | 0) + /* @__PURE__ */ Math.imul(x, y) | 0;
  };
}
export function applied(x) {
  return (y) => {
    return /* @__PURE__ */ Math.imul(x, x) + /* @__PURE__ */ Math.imul(y, y) | 0;
  };
}
export function derived(x) {
  return (y) => {
    return /* @__PURE__ */ Math.imul(x, x) + /* @__PURE__ */ Math.imul(y, y) | 0;
  };
}
export function shared(x) {
  return Library.duplicate(combineBoxIntDict)(x);
}
export function overridden(x) {
  return x + x | 0;
}
export function partial(x) {
  return combineBoxIntDictCombine(x);
}
export function staged(combineADict) {
  return (x) => {
    return (y) => {
      const f = Library.combine(combineADict)(x);
      return f(y);
    };
  };
}
export function throughPartial(x) {
  return (y) => {
    return /* @__PURE__ */ Math.imul(x, x) + /* @__PURE__ */ Math.imul(y, y) | 0;
  };
}
export function forwarded(x) {
  return (y) => {
    return Library.count(x)(y);
  };
}
export function kept(x) {
  return (y) => {
    const combine = Library.combineKeep.combine;
    return combine(x)(y);
  };
}
export function withEmpty(monoidADict) {
  return (x) => Data_Semigroup.append(monoidADict.Semigroup0())(x)(Data_Monoid.mempty(monoidADict));
}
export function emptyMember(x) {
  return x + (0 | 0) | 0;
}
export function callback(x) {
  return (r) => {
    const f = r.f;
    return f(x, (/* @__PURE__ */ Math.imul(x, x) + /* @__PURE__ */ Math.imul(x, 3 | 0) | 0) + /* @__PURE__ */ Math.imul(x, 4 | 0) | 0);
  };
}
export function selected(x) {
  return (r) => {
    const f = r.f;
    return f(x, (/* @__PURE__ */ Math.imul(x, x) + /* @__PURE__ */ Math.imul(x, 3 | 0) | 0) + /* @__PURE__ */ Math.imul(x, 4 | 0) | 0);
  };
}
export function select(dictionary) {
  return dictionary.select;
}
export function fromMember(x) {
  return (r) => {
    const f = r.f;
    return f(x, (/* @__PURE__ */ Math.imul(x, x) + /* @__PURE__ */ Math.imul(x, 3 | 0) | 0) + /* @__PURE__ */ Math.imul(x, 4 | 0) | 0);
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
      return r.has(f(x));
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
    const a = f(n);
    const f$1 = r.f;
    return f$1(a);
  };
}
export function throughEither(r) {
  return (t) => {
    return (b) => {
      return r.has((() => {
        const composeInner = b ? t : Control_Category.identity(Control_Category.categoryFn);
        return composeInner(3 | 0);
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
