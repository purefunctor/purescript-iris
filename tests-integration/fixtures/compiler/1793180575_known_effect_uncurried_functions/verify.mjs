import { deepStrictEqual, strictEqual } from "node:assert/strict";
import * as Effect_Ref from "./output/Effect.Ref/index.js";
import * as Main from "./output/Main/index.js";

const reference = Effect_Ref.new(1)();
strictEqual(Main.addToReference.length, 2);
strictEqual(Main.addToReference(reference, 2), 3);
strictEqual(Effect_Ref.read(reference)(), 3);

const calls = [];
const recordCall = (target, amount) => {
  calls.push(amount);
  return Effect_Ref.read(target)() + amount;
};
const addFive = Main.addFive(recordCall)(reference);
deepStrictEqual(calls, []);
strictEqual(addFive(), 8);
strictEqual(addFive(), 8);
deepStrictEqual(calls, [5, 5]);
strictEqual(Main.addFive(Main.addToReference)(reference)(), 8);
strictEqual(Effect_Ref.read(reference)(), 8);

const add = Main.add(reference);
const twice = Main.addTwice(reference);
strictEqual(Effect_Ref.read(reference)(), 8);
strictEqual(twice(), 13);
strictEqual(add(4)(), 17);
strictEqual(twice(), 22);

const amounts = [];
const increment = Main.increment((amount) => {
  amounts.push(amount);
  return amount;
})(reference);
deepStrictEqual(amounts, [1]);
strictEqual(Effect_Ref.read(reference)(), 22);
strictEqual(increment(), undefined);
strictEqual(increment(), undefined);
strictEqual(Effect_Ref.read(reference)(), 24);
deepStrictEqual(amounts, [1]);

const messages = [];
const logTwice = Main.logTwice((message) => {
  messages.push(message);
})("hello");
deepStrictEqual(messages, []);
logTwice();
deepStrictEqual(messages, ["hello", "hello!"]);

const inverted = Main.inverted(reference)(n => {
  amounts.push(n);
  return n;
});
deepStrictEqual(amounts, [1, 3]);
strictEqual(Effect_Ref.read(reference)(), 24);
strictEqual(inverted(), ~27);
strictEqual(inverted(), ~30);
deepStrictEqual(amounts, [1, 3]);
