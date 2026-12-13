import { deepStrictEqual } from "node:assert/strict";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import { run } from "./output/Main/index.js";

const reports = [];
run((message) => () => reports.push(message))();
await new Promise((resolve) => setTimeout(resolve, 100));
deepStrictEqual(reports, [
  "forked",
  "canceler",
  "killed",
  "sleeping cancelled",
  "finished succeeded",
  "done",
]);

const events = [];
const environment = { get cancel() { events.push("cancel"); } };
const canceler = Eff.service({ getService: env => env.cancel });
const start = Eff.run(environment);
const record = exit => () => { events.push(exit.tag ?? exit); };
start(Eff.async(done => () => {
  done({ tag: "Right", _1: 42 })();
  return canceler;
}))(record)();
const pending = start(Eff.async(() => () => canceler))(record)();
deepStrictEqual(events, ["Succeeded"]);
start(Eff.kill(pending))(record)();
deepStrictEqual(events, ["Succeeded", "cancel", "Cancelled", "Succeeded"]);

events.length = 0;
const target = start(Eff.async(() => () => canceler))(() => () => {
  throw new Error("observer");
})();
const observer = new Promise(resolve => process.once("uncaughtException", resolve));
start(Eff.kill(target))(record)();
deepStrictEqual(events, ["cancel", "Succeeded"]);
deepStrictEqual((await observer).message, "observer");

events.length = 0;
let resume;
const wait = Eff.async(done => () => {
  resume = done({ tag: "Right", _1: undefined });
  return canceler;
});
const self = start(Eff.bindEff.bind(wait)(() => Eff.async(done => () => {
  done({ tag: "Right", _1: undefined })();
  start(Eff.kill(self))(record)();
  events.push("registered");
  return canceler;
})))(record)();
resume();
deepStrictEqual(events, ["registered", "cancel", "Cancelled", "Succeeded"]);

events.length = 0;
const guarded = start(Eff.finally(wait)(Eff.async(() => () => canceler)))(record)();
start(Eff.kill(guarded))(record)();
start(Eff.kill(guarded))(record)();
deepStrictEqual(events, ["cancel"]);
resume();
deepStrictEqual(events, ["cancel", "Cancelled", "Succeeded", "Succeeded"]);
