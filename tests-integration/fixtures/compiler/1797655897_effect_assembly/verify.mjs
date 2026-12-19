import { deepStrictEqual } from "node:assert/strict";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import { program, testProgram } from "./output/Main/index.js";

const run = start => {
  const events = [];
  const log = message => Eff.liftEffect(() => { events.push(message); });
  Eff.run({})(start(log))(exit => () => { events.push(exit.tag); })();
  return events;
};

deepStrictEqual(run(program), [
  "open",
  "users primary",
  "orders primary",
  "report primary+primary",
  "close",
  "Succeeded",
]);

deepStrictEqual(run(testProgram), [
  "users mock",
  "orders mock",
  "report mock+mock",
  "Succeeded",
]);
