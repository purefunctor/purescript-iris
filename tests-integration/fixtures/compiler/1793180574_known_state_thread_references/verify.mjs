import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import * as STRef from "./output/Control.Monad.ST.Internal/index.js";
import * as Main from "./output/Main/index.js";

const newCounter = Main.newCounter(1);
const counter = newCounter();
const anotherCounter = newCounter();
strictEqual(STRef.read(counter)(), 1);
STRef.write(2)(counter)();
strictEqual(STRef.read(anotherCounter)(), 1);

const libraryCounter = STRef.new(5)();
const readCounter = Main.readCounter(libraryCounter);
STRef.write(6)(libraryCounter)();
strictEqual(readCounter(), 6);

const resetCounter = Main.resetCounter(libraryCounter);
strictEqual(STRef.read(libraryCounter)(), 6);
strictEqual(resetCounter(), 0);
strictEqual(STRef.read(libraryCounter)(), 0);

const incrementCounter = Main.incrementCounter(libraryCounter);
STRef.write(41)(libraryCounter)();
strictEqual(incrementCounter(), 42);
strictEqual(incrementCounter(), 43);
strictEqual(STRef.read(libraryCounter)(), 43);

strictEqual(Main.countTwice(3), 84);
deepStrictEqual(Main.swapCounter(7), { previous: 7, current: 8 });

const left = Main.Cursor(i => 10 * i)(counter);
const right = Main.Cursor(i => i)(libraryCounter);
const pair = Main.pair(left)(right);
STRef.write(7)(counter)();
strictEqual(pair(), 113);
strictEqual(pair(), 124);
strictEqual(Main.pair(left)(Main.Cursor(i => i)(counter))(), 100);
strictEqual(Main.triple(left)(), 330);

const remaining = Main.remaining(libraryCounter)(17);
STRef.write(5)(libraryCounter)();
strictEqual(remaining(), 12);
strictEqual(remaining(), 5);

const reverseSign = Main.reverseSign(libraryCounter)(42);
strictEqual(reverseSign(), -5);
strictEqual(reverseSign(), 5);

const calls = [];
const captured = Main.capture(i => { calls.push(i); return i * 3; });
deepStrictEqual(calls, [1, 2]);
strictEqual(captured(9), 6);
strictEqual(captured(1), -2);
deepStrictEqual(calls, [1, 2]);
throws(() => Main.capture(i => { throw new Error(`read ${i}`); }), /read 1/);
