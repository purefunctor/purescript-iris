import { deepStrictEqual, throws } from "node:assert/strict";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import { boom } from "./output/Main/foreign.js";
import { launchDefect, run } from "./output/Main/index.js";

const reports = [];
const report = (message) => () => reports.push(message);
run(report)();
await new Promise((resolve) => setTimeout(resolve, 100));
deepStrictEqual(reports, [
  "released",
  "sibling completed",
  "await: died boom",
  "attempt: died boom",
  "cleanup over typed: died cleanup",
  "body over cleanup: died body",
  "kill with failing finalizer: died finalizer",
  "null: died null",
  "hostile: died non-error value",
  "parent continues",
]);

reports.length = 0;
throws(() => launchDefect(report)(), { message: "root" });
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
  throws(resume, { message });
  deepStrictEqual(observed, [
    { tag: "Succeeded", _1: { tag: "Succeeded", _1: 42 } },
  ]);
}
