import { deepStrictEqual } from "node:assert/strict";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import { boom } from "./output/Main/foreign.js";
import { launchDefect, run } from "./output/Main/index.js";

const reports = [];
const report = (message) => () => reports.push(message);
run(report)();
await new Promise((resolve) => setTimeout(resolve, 100));
deepStrictEqual(reports, [
  "released",
  "await: died boom",
  "sibling completed",
  "attempt: died boom",
  "cleanup over typed: died cleanup",
  "body over cleanup: died body",
  "kill with failing finalizer: died finalizer",
  "null: died null",
  "hostile: died non-error value",
  "parent continues",
]);

reports.length = 0;
const defects = [];
const capture = error => defects.push(error.message);
process.on("uncaughtException", capture);
launchDefect(report)();
Eff.run({})(Eff.supervise(Eff.fork(Eff.liftEffect(boom("child")))))(() => () => {})();
const launch = Eff.launch({ onUncaught: report })({});
const observedRoot = launch(Eff.liftEffect(boom("observed")))();
await Promise.resolve();
Eff.run({})(Eff.await(observedRoot))(() => () => {})();
const target = launch(Eff.async(() => () => Eff.liftEffect(boom("canceler"))))();
Eff.run({})(Eff.kill(target))(() => () => {})();
deepStrictEqual(defects, []);
deepStrictEqual(reports, []);

const exits = [];
const onExit = exit => () => {
  exits.push([exit.tag, exit._1.message]);
};
Eff.run({})(Eff.liftEffect(boom("action")))(onExit)();
deepStrictEqual(exits, [["Died", "action"]]);

const environment = { get service() { throw new Error("startup"); } };
const service = Eff.service({ getService: env => env.service });
Eff.run(environment)(service)(onExit)();
deepStrictEqual(exits, [["Died", "action"], ["Died", "startup"]]);

exits.length = 0;
Eff.run(environment)(Eff.fork(service))(parent => () => {
  exits.push([parent.tag]);
  Eff.run({})(Eff.await(parent._1))(child => () => {
    exits.push([child.tag, child._1.tag, child._1._1.message]);
  })();
})();
Eff.run(environment)(Eff.finally(service)(Eff.liftEffect(boom("body"))))(onExit)();
deepStrictEqual(exits, [["Succeeded"], ["Succeeded", "Died", "startup"], ["Died", "body"]]);

for (const [message, callback] of [["construct", boom("construct")], ["execute", () => boom("execute")]]) {
  let resume;
  const pending = Eff.async(done => () => {
    resume = done({ tag: "Right", _1: 42 });
    return Eff.liftEffect(() => {});
  });
  const fiber = Eff.run({})(pending)(callback)();
  const observed = [];
  Eff.run({})(Eff.await(fiber))(exit => () => { observed.push(exit); })();
  await Promise.resolve().then(resume).catch(() => reports.push(message));
  deepStrictEqual(observed, [
    { tag: "Succeeded", _1: { tag: "Succeeded", _1: 42 } },
  ]);
}
await new Promise(resolve => setTimeout(resolve, 0));
process.off("uncaughtException", capture);
deepStrictEqual(defects, ["root", "child", "canceler", "construct", "execute"]);
deepStrictEqual(reports, []);
