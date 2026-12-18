import { deepStrictEqual } from "node:assert/strict";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import * as Fiber from "./output/Iris.Effect.Fiber/index.js";
import { concurrent, serial } from "./output/Main/index.js";

const events = [];
const mark = label => Eff.liftEffect(() => { events.push(label); });
const run = program => Eff.run({})(program(mark("use")))(exit => () => {
  events.push(exit.tag === "Died" ? exit._1.message : exit.tag ?? exit);
})();
let resume;
const pending = cleanup => Eff.async(done => () => {
  events.push("waiting");
  resume = done({ tag: "Right", _1: undefined });
  return cleanup;
});
const wait = pending(mark("cancel"));
for (const start of [serial, concurrent]) {
  events.length = 0;
  run(start(wait)(mark("ready")));
  deepStrictEqual(events, start === serial ? ["waiting"] : ["waiting", "ready"]);
  resume();
  deepStrictEqual(events, ["waiting", "ready", "use", "Succeeded"]);
}

const die = message => Eff.liftEffect(() => { throw new Error(message); });
for (const [failure, expected] of [[Eff.fail("bad"), "Failed"], [die("broken"), "broken"]]) {
  events.length = 0;
  run(concurrent(wait)(failure));
  deepStrictEqual(events, ["waiting", "cancel", expected]);
  events.length = 0;
  run(concurrent(failure)(wait));
  deepStrictEqual(events, ["waiting", "cancel", expected]);
}

events.length = 0;
run(concurrent(pending(die("cleanup")))(Eff.fail("bad")));
deepStrictEqual(events, ["waiting", "cleanup"]);

events.length = 0;
let failLeft;
const left = Eff.async(done => () => {
  failLeft = done({ tag: "Left", _1: "left" });
  return mark("cancel left");
});
run(concurrent(left)(wait));
deepStrictEqual(events, ["waiting"]);
failLeft();
deepStrictEqual(events, ["waiting", "cancel", "Failed"]);

events.length = 0;
const fiber = run(concurrent(pending(mark("cancel first")))(pending(mark("cancel second"))));
deepStrictEqual(events, ["waiting", "waiting"]);
Fiber.killFiber(fiber)(() => {})();
const cancels = events.slice(2, 4).sort();
deepStrictEqual([cancels, events.slice(4)], [["cancel first", "cancel second"], ["Cancelled"]]);
