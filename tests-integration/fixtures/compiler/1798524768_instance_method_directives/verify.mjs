import { strictEqual } from "node:assert/strict";
import {
  applied, callback, chain, chainReader, chosen, composed, derived, direct, emptyMember, flipped, forwarded,
  fromMember, immediate, kept, matched, method, nested, overridden, partial, repeated, selected,
  shared, throughEither, throughPartial, uncurried, unwrapped
} from "./output/Main/index.js";

strictEqual(direct(3)(5), 43);
strictEqual(applied(3)(5), 34);
strictEqual(derived(3)(5), 34);
strictEqual(shared(3), 6);
strictEqual(overridden(3), 6);
strictEqual(throughPartial(3)(5), 34);
strictEqual(forwarded(3)(5), 8);
strictEqual(kept(3)(5), 8);
strictEqual(emptyMember(7), 7);

const combine = partial(3);
strictEqual(combine(5), 34);
strictEqual(combine(2), 13);

const receiver = {
  f(a, b) {
    strictEqual(this, undefined);
    return a + b;
  }
};
strictEqual(callback(3)(receiver), 33);
strictEqual(selected(3)(receiver), 33);
strictEqual(fromMember(3)(receiver), 33);
strictEqual(method(new Set(["a"])), true);
strictEqual(immediate(new Set(["a"])), true);
strictEqual(composed(new Set(["A"]))((x) => x.toUpperCase())("a"), true);
const contains = throughEither(new Set([4]))(x => x + 1);
strictEqual(contains(true), true);
strictEqual(contains(false), false);
strictEqual(nested(new Set(["a"])), true);
strictEqual(chosen(new Set(["a"]))(new Set()), true);
strictEqual(unwrapped(new Set(["a"]))("a"), true);
strictEqual(matched(new Set(["a"]))("a"), true);

const difference = {
  f(x) {
    strictEqual(this, undefined);
    return y => x - y;
  }
};
strictEqual(flipped(difference), 1);
strictEqual(uncurried(difference), -1);

strictEqual(chain(x => x + 1)(x => y => 10 * x + y)(3), 43);
strictEqual(chainReader.next(x => x + 1)(x => function (y) {
  strictEqual(this, undefined);
  return 10 * x + y;
})(3), 43);
strictEqual(repeated({
  f(x) {
    strictEqual(this, undefined);
    return x + 1;
  }
})(3), 5);
