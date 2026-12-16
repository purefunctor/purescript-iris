import { deepStrictEqual } from "node:assert/strict";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import { program } from "./output/Main/index.js";

const events = [];
const run = Eff.run({});
const mark = label => Eff.liftEffect(() => { events.push(label); });
const die = label => Eff.liftEffect(() => { throw new Error(label); });
const record = exit => () => {
  events.push(exit.tag === "Died" ? exit._1.message : exit._1 ?? exit.tag ?? exit);
};
const resources = program(mark("open"))(mark("close"));
const pending = Eff.async(() => () => mark("cancel use"));
let stopped;
const child = Eff.async(() => () => Eff.async(done => () => {
  events.push("stop child");
  stopped = done({ tag: "Right", _1: undefined });
  return mark("interrupted cleanup");
}));

run(resources(mark("disconnect"))(Eff.fail("startup"))(child)(mark("unexpected")))(record)();
deepStrictEqual(events, ["open", "disconnect", "close", "startup"]);

for (const [use, disconnect, outcome] of [
  [mark("use"), mark("disconnect"), "Succeeded"],
  [mark("use"), Eff.fail("release"), "release"],
  [Eff.fail("body"), Eff.fail("release"), "body"],
  [Eff.fail("body"), die("release defect"), "release defect"],
  [die("body defect"), die("release defect"), "body defect"],
  [pending, mark("disconnect"), "Cancelled"],
]) {
  events.length = 0;
  const parent = run(resources(disconnect)(mark("startup"))(child)(use))(record)();
  if (use === pending) run(Eff.kill(parent))(() => () => {})();
  const before = ["open", "startup"];
  if (outcome === "Succeeded" || outcome === "release") before.push("use");
  if (use === pending) before.push("cancel use");
  before.push("stop child");
  deepStrictEqual(events, before);
  stopped();
  if (outcome === "Succeeded" || use === pending) before.push("disconnect");
  deepStrictEqual(events, [...before, "close", outcome]);
}

events.length = 0;
let resume;
const gate = Eff.async(done => () => {
  resume = done({ tag: "Right", _1: undefined });
  return mark("interrupted open");
});
const open = Eff.bindEff.bind(gate)(() => Eff.liftEffect(() => {
  events.push("acquired");
  run(Eff.kill(parent))(() => () => events.push("stopped"))();
}));
const parent = run(program(open)(mark("close"))(mark("disconnect"))(mark("startup"))(child)(mark("use")))(record)();
resume();
deepStrictEqual(events, ["acquired", "close", "Cancelled", "stopped"]);
