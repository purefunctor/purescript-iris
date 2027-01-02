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

const sum = { f: (a, b) => a + b };
strictEqual(callback(3)(sum), 33);
strictEqual(selected(3)(sum), 33);
strictEqual(fromMember(3)(sum), 33);

const singleton = value => ({ has: key => key === value });
const store = singleton("a");
strictEqual(method(store), true);
strictEqual(immediate(store), true);
strictEqual(composed(singleton("A"))(x => x.toUpperCase())("a"), true);
const contains = throughEither(singleton(4))(x => x + 1);
strictEqual(contains(true), true);
strictEqual(contains(false), false);
strictEqual(nested(store), true);
strictEqual(chosen(store)(singleton("b")), true);
strictEqual(unwrapped(store)("a"), true);
strictEqual(matched(store)("a"), true);

const difference = { f: x => y => x - y };
strictEqual(flipped(difference), 1);
strictEqual(uncurried(difference), -1);

strictEqual(chain(x => x + 1)(x => y => 10 * x + y)(3), 43);
strictEqual(chainReader.next(x => x + 1)(x => y => 10 * x + y)(3), 43);
strictEqual(repeated({ f: x => x + 1 })(3), 5);
