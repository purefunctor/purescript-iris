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
const start = Eff.run(environment)(service)(onExit);
throws(start, { message: "startup" });
deepStrictEqual(exits, [["Died", "action"]]);
