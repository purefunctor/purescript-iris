import { deepStrictEqual, throws } from "node:assert/strict";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import { run } from "./output/Main/index.js";

const reports = [];
run((message) => () => reports.push(message))();
await new Promise((resolve) => setTimeout(resolve, 100));
deepStrictEqual(reports, [
  "forked",
  "canceler",
  "killed",
  "sleeping failed stop",
  "finished succeeded",
  "done",
]);

const events = [];
const environment = { get cancel() { events.push("cancel"); } };
const canceler = Eff.service({ getService: env => env.cancel });
const start = Eff.run(environment);
const record = exit => () => { events.push(exit.tag); };
start(Eff.async(done => () => {
  done({ tag: "Right", _1: 42 })();
  return canceler;
}))(record)();
const pending = start(Eff.async(() => () => canceler))(record)();
deepStrictEqual(events, ["Succeeded"]);
start(Eff.kill("stop")(pending))(record)();
deepStrictEqual(events, ["Succeeded", "cancel", "Failed", "Succeeded"]);

events.length = 0;
const target = start(Eff.async(() => () => canceler))(() => () => {
  throw new Error("observer");
})();
throws(start(Eff.kill("stop")(target))(record), { message: "observer" });
deepStrictEqual(events, ["cancel", "Succeeded"]);

events.length = 0;
let resume;
const wait = Eff.async(done => () => {
  resume = done({ tag: "Right", _1: undefined });
  return canceler;
});
const self = start(Eff.bindEff.bind(wait)(() => Eff.async(done => () => {
  done({ tag: "Right", _1: undefined })();
  start(Eff.kill("self")(self))(record)();
  events.push("registered");
  return canceler;
})))(record)();
resume();
deepStrictEqual(events, ["registered", "cancel", "Failed", "Succeeded"]);
