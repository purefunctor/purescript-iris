import * as Control_Category from "../Control.Category/index.js";
import * as Data_Either from "../Data.Either/index.js";
import * as Data_Function from "../Data.Function/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Data_Tuple from "../Data.Tuple/index.js";
import * as Library from "../Library/index.js";
export function direct(x) {
  return (y) => {
    return Library.combine(Library.combineInt)(x)(y);
  };
}
export function applied(x) {
  return (y) => {
    return combineBoxIntDictCombine(x)(y);
  };
}
export function derived(x) {
  return (y) => {
    return Library.combine(Library.combineWrapped)(x)(y);
  };
}
export function shared(x) {
  return Library.duplicate(combineBoxIntDict)(x);
}
export function overridden(x) {
  return Library.duplicate(Library.combineWrapped)(x);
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
    return staged(combineBoxIntDict)(x)(y);
  };
}
export function forwarded(x) {
  return (y) => {
    return Library.combine(Library.combineCount)(x)(y);
  };
}
export function kept(x) {
  return (y) => {
    return staged(Library.combineKeep)(x)(y);
  };
}
export function withEmpty(monoidADict) {
  return (x) => Data_Semigroup.append(monoidADict.Semigroup0())(x)(Data_Monoid.mempty(monoidADict));
}
export function emptyMember(x) {
  return withEmpty(Library.monoidCount)(x);
}
export function callback(x) {
  return (r) => {
    return invokeCountDictInvoke(x)(r.f);
  };
}
export function selected(x) {
  return (r) => {
    return invokeCountDictInvoke(x)(((section333) => section333.f)(r));
  };
}
export function select(dictionary) {
  return dictionary.select;
}
export function fromMember(x) {
  return (r) => {
    return invokeCountDictInvoke(x)(select(selectHandler)(r));
  };
}
export function method(r) {
  return r.has("a");
}
export function immediate(r) {
  return ((h) => h("a"))(r.has);
}
export function composed(r) {
  return (f) => {
    return (x) => {
      const composeOuter = r.has;
      const $result = (composeArgument) => composeOuter(f(composeArgument));
      return $result(x);
    };
  };
}
export function nested(r) {
  return ((x) => ((h) => h(x))(r.has))("a");
}
export function chosen(r) {
  return (s) => {
    return (false ? s.has : r.has)("a");
  };
}
export function unwrapped(store) {
  return (key) => {
    let $result;
    $case: {
      const s = store;
      $result = s.has;
      break $case;
    }
    const has = $result;
    return has(key);
  };
}
export function matched(store) {
  return (key) => {
    let $result;
    const s = store;
    $result = s.has;
    return $result(key);
  };
}
export function flipped(r) {
  return Data_Function.flip(r.f)(1 | 0)(2 | 0);
}
export function uncurried(r) {
  return Data_Tuple.uncurry(r.f)({
    tag: "Tuple",
    _1: 1 | 0,
    _2: 2 | 0
  });
}
export function run(f) {
  return (s) => {
    return f(s);
  };
}
export function chain(m) {
  return (k) => {
    return (s) => run(k(run(m)(s)))(s);
  };
}
export function next(dictionary) {
  return dictionary.next;
}
export function repeated(r) {
  return (n) => {
    return run(next(chainReader)(functorReaderDictMap(r.f)((s) => s))((a) => functorReaderDictMap(r.f)(($int) => a)))(n);
  };
}
export function throughEither(r) {
  return (t) => {
    return (b) => {
      const $function = Data_Either.either(Data_Function.const(false));
      const composeOuter = r.has;
      const composeInner = b ? t : Control_Category.identity(Control_Category.categoryFn);
      const $result = (composeArgument) => composeOuter(composeInner(composeArgument));
      return $function($result)({
        tag: "Right",
        _1: 3 | 0
      });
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
