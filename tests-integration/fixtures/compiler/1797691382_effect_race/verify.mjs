import { deepStrictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const collect = (entry, count) => new Promise(resolve => {
  const events = [];
  entry(event => () => {
    events.push(event);
    if (events.length === count) resolve(events);
  })();
});

const left = await collect(Main.leftWins, 5);
deepStrictEqual(left.slice(0, 2).sort(), ["cancel child", "cancel right"]);
deepStrictEqual(left.slice(2, 4).sort(), ["child", "right"]);
deepStrictEqual(left.slice(4), ["left"]);
deepStrictEqual(await collect(Main.rightWins, 3), ["cancel left", "left", "failed: right"]);
deepStrictEqual(await collect(Main.defect, 1), ["died: broken"]);
deepStrictEqual(await collect(Main.cancelled, 1), ["cancelled"]);

const interrupted = await collect(Main.interrupt, 6);
deepStrictEqual(interrupted.slice(0, 2).sort(), ["cancel left", "cancel right"]);
deepStrictEqual(interrupted.slice(2, 4).sort(), ["left", "right"]);
deepStrictEqual(interrupted.slice(4), ["cancelled", "done"]);

const defects = [];
const record = error => defects.push(error.message);
process.on("uncaughtException", record);
const first = await collect(Main.losingDefect, 1);
const cleanup = await collect(Main.cleanupDefect, 1);
await new Promise(resolve => setTimeout(resolve, 0));
process.off("uncaughtException", record);
deepStrictEqual(first, ["first"]);
deepStrictEqual(cleanup, ["first"]);
deepStrictEqual(defects, ["late", "cleanup"]);
