import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.total, 20);

const calls = [];
const argument = n => {
  calls.push(n);
  return n * 5;
};
const subtract = Main.partial(argument);
deepStrictEqual(calls, [3]);
strictEqual(subtract(6), 9);
strictEqual(subtract(4), 11);

const invoke = Main.invoke(argument);
strictEqual(invoke({
  get run() {
    calls.push("read");
    return x => {
      calls.push(x);
      return y => x - y;
    };
  },
}), -5);
throws(() => invoke({ get run() { throw new Error("read"); } }), /read/);
deepStrictEqual(calls, [3, "read", 1, 5, 2]);
