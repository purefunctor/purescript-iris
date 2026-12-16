import { deepStrictEqual, equal } from "node:assert/strict";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import { programs } from "./output/Main/index.js";

const run = Eff.run({});
const opens = [];
const events = [];
const mark = label => Eff.liftEffect(() => { events.push(label); });
const open = Eff.async(done => () => {
  opens.push(done);
  return mark("interrupted open");
});
const actions = programs(open)(id => mark(`close ${id}`))(mark);
const start = action => run(action)(exit => () => events.push(exit))();
const ready = id => opens.shift()({ tag: "Right", _1: id })();
const branches = ["finance", "inventory"];
deepStrictEqual(opens, []);
start(actions.shared);
start(actions.shared);
deepStrictEqual(events, [...branches, ...branches]);
equal(opens.length, 2);
ready(1);
ready(2);
deepStrictEqual(events.slice(4), [
  "close 1", { tag: "Succeeded", _1: 11 },
  "close 2", { tag: "Succeeded", _1: 22 },
]);

for (const action of [actions.fresh, actions.distinct]) {
  events.length = 0;
  start(action);
  equal(opens.length, 2);
  ready(3);
  deepStrictEqual(events, branches);
  ready(4);
  deepStrictEqual(events, [...branches, "close 4", "close 3", { tag: "Succeeded", _1: 34 }]);
}

events.length = 0;
start(actions.shared);
equal(opens.length, 1);
opens.shift()({ tag: "Left", _1: "failed open" })();
deepStrictEqual(events, [...branches, { tag: "Failed", _1: "failed open" }]);

events.length = 0;
start(actions.distinct);
opens.pop()({ tag: "Left", _1: "failed sibling" })();
deepStrictEqual(events, branches);
ready(6);
deepStrictEqual(events, [...branches, "close 6", { tag: "Failed", _1: "failed sibling" }]);

events.length = 0;
const defect = new Error("broken database");
const broken = Eff.liftEffect(() => {
  events.push("broken open");
  throw defect;
});
start(programs(broken)(() => mark("unexpected close"))(mark).shared);
deepStrictEqual(events, [...branches, "broken open", { tag: "Died", _1: defect }]);

events.length = 0;
const parent = start(actions.shared);
run(Eff.kill(parent))(() => () => events.push("stopped"))();
deepStrictEqual(events, branches);
ready(5);
deepStrictEqual(events, [...branches, "close 5", "Cancelled", "stopped"]);
