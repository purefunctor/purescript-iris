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
deepStrictEqual(events, ["cancel", "Succeeded", "cancel"]);
start(Eff.kill("stop")(pending))(record)();
deepStrictEqual(events, ["cancel", "Succeeded", "cancel", "Failed", "Succeeded"]);
