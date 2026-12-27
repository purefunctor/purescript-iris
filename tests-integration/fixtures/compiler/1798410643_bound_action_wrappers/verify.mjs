import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const events = [];
const make = (n) => {
  events.push(`make ${n}`);
  return () => {
    events.push(`run ${n}`);
    return n;
  };
};

const paired = Main.paired(make);
const ignored = Main.ignored(make);
deepStrictEqual(events, ["make 1", "make 2", "make 3"]);
events.length = 0;

for (let i = 0; i < 2; i++) {
  strictEqual(paired(), 2);
  strictEqual(ignored(), undefined);
}
deepStrictEqual(events, ["run 1", "run 2", "run 3", "run 1", "run 2", "run 3"]);

events.length = 0;
const sequenced = Main.sequenced(make);
deepStrictEqual(events, ["make 4"]);
sequenced();
sequenced();
deepStrictEqual(events, ["make 4", "run 4", "make 5", "run 5", "run 4", "make 5", "run 5"]);
strictEqual(Main.accumulate(5), 10);

events.length = 0;
const failing = Main.paired((n) => () => {
  events.push(n);
  throw new Error(`failure ${n}`);
});
throws(failing, /failure 1/);
deepStrictEqual(events, [1]);
strictEqual(Main.twice(5), 7);
