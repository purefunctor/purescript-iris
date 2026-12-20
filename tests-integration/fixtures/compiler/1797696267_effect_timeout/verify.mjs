import { deepStrictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const events = [];
await new Promise(resolve => Main.expires(event => () => {
  events.push(event);
  if (event === "expired") resolve();
})());
deepStrictEqual(events, ["cancel", "cleanup", "expired"]);

const setTimer = globalThis.setTimeout;
globalThis.setTimeout = (callback, delay) => {
  if (delay !== 60000) return setTimer(callback, delay);
  events.push("armed");
  return callback;
};
globalThis.clearTimeout = () => events.push("cleared");
for (const [entry, expected] of [
  [Main.finishes, ["armed", "setup", "cleared", "early"]],
  [Main.fails, ["armed", "cleared", "failed: early"]],
  [Main.cancelled, ["armed", "cleared", "cancelled"]],
  [Main.defect, ["armed", "cleared", "died: broken"]],
]) {
  events.length = 0;
  entry(event => () => events.push(event))();
  deepStrictEqual(events, expected);
}
