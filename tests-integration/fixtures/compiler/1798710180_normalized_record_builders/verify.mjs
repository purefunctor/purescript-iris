import { deepStrictEqual, notStrictEqual, strictEqual, throws } from "node:assert/strict";
import * as Main from "./output/Main/index.js";
import * as Override from "./output/Override/index.js";

const adjust = Main.adjust(function (x) {
  strictEqual(this, undefined);
  return x + 1;
});
let reads = 0;
const source = Object.freeze({ get x() { return ++reads; } });
const first = adjust(source);
const second = adjust(source);
deepStrictEqual(first, { x: 2, y: 7 });
deepStrictEqual(second, { x: 3, y: 7 });
notStrictEqual(first, second);
strictEqual(reads, 2);

const prototype = { tag: 17 };
const copy = adjust({ x: 3, ["__proto__"]: prototype });
strictEqual(Object.getPrototypeOf(copy), prototype);
strictEqual(Object.hasOwn(copy, "__proto__"), false);

function handler(n) {
  return this === undefined ? n : this.x + n;
}
strictEqual(Main.capture({ x: 13 }).x(), 13);
strictEqual(Main.direct(handler), 15);
strictEqual(Main.detached(handler), 4);
strictEqual(Main.beside((n) => n * 2)(() => handler)(5), 23);
deepStrictEqual(Main.options(41), { port: 42, secure: true });
deepStrictEqual(Main.overridden(41), { port: 42 });
deepStrictEqual(Override.merged(17), { x: 3, y: 17 });
strictEqual(Main.literalTotal(11), 19);
strictEqual(Main.sourceTotal(source), 11);
strictEqual(reads, 3);
deepStrictEqual(Main.reshape(8), { y: 3 });
deepStrictEqual(Main.reshapeUnknown(8)(Object.freeze({ x: 12 })), { y: 12 });
throws(() => Main.overwrite(() => { throw new Error("overwritten"); })(handler), /overwritten/);
throws(() => Main.overwriteTwice(() => { throw new Error("twice"); })(6), /twice/);

const inputs = [];
deepStrictEqual(Main.overwriteInput((n) => {
  inputs.push(n);
  return n * 3;
})(5), { x: 9 });
deepStrictEqual(inputs, [5, 15]);

throws(() => Main.discardHooks(() => { throw new Error("captured"); })(5), /captured/);
deepStrictEqual(Main.discardHooks((n) => n * 3)(5)(7), { port: 8, count: 0 });
throws(() => Main.discardRecursive(() => { throw new Error("recursive"); })(5), /recursive/);
deepStrictEqual(Main.discardGlobal(13), { port: 14, count: 0 });

const events = [];
const make = (n) => {
  events.push(n);
  return (x) => {
    events.push([n, x]);
    return x + n;
  };
};
const result = Main.ordered(make)((n) => {
  events.push(n);
  return { x: 11 };
});
deepStrictEqual(events, [1, 2, 3, [2, 11], [1, 7]]);
deepStrictEqual(result, { x: 13, y: 8 });
