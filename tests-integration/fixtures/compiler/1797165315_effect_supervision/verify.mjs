import { deepStrictEqual } from "node:assert/strict";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import { nested, scoped } from "./output/Main/index.js";

const run = Eff.run({});
const events = [];
const mark = label => Eff.liftEffect(() => { events.push(label); });
const record = exit => () => { events.push(exit.tag ?? exit); };
run(nested(mark("outer"))(mark("inner"))(mark("between")))(record)();
deepStrictEqual(events, ["inner", "between", "outer", "Succeeded"]);

const pending = Eff.async(() => () => mark("body"));
events.length = 0;
let detached;
run(Eff.fork(pending))(exit => () => { detached = exit._1; })();
deepStrictEqual(events, []);
run(Eff.kill(detached))(record)();
deepStrictEqual(events, ["body", "Succeeded"]);

events.length = 0;
const forkDuringCleanup = Eff.async(() => () => Eff.fork(mark("escaped")));
run(Eff.supervise(Eff.fork(forkDuringCleanup)))(record)();
deepStrictEqual(events, ["Succeeded"]);

const defect = Eff.liftEffect(() => { throw new Error("broken"); });
for (const [body, expected] of [
  [mark("body"), "Succeeded"],
  [Eff.fail("error"), "Failed"],
  [defect, "Died"],
  [pending, "Cancelled"],
]) {
  events.length = 0;
  const releases = new Map();
  const cleanup = label => Eff.async(done => () => {
    releases.set(label, done({ tag: "Right", _1: undefined }));
    return mark("interrupted cleanup");
  });
  const parent = run(scoped(cleanup("child"))(cleanup("grandchild"))(body))(record)();
  if (body === pending) run(Eff.kill(parent))(record)();
  const started = expected === "Succeeded" || body === pending ? ["body"] : [];
  deepStrictEqual([...releases.keys()].sort(), ["child", "grandchild"]);
  releases.get("child")();
  deepStrictEqual(events, started);
  releases.get("grandchild")();
  deepStrictEqual(events, body === pending ? ["body", "Cancelled", "Succeeded"] : [...started, expected]);
}
