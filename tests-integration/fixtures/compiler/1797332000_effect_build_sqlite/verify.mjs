import { deepStrictEqual, equal, throws } from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { mock } from "node:test";
import { Memory, Path } from "./output/Config/index.js";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import { checkout } from "./output/Main/index.js";

const close = mock.method(DatabaseSync.prototype, "close");
const run = action => {
  const before = close.mock.callCount();
  const exits = [];
  Eff.run({})(action)(exit => () => {
    equal(close.mock.callCount(), before + 1);
    const database = close.mock.calls[before].this;
    throws(() => database.prepare("SELECT 1"), { code: "ERR_INVALID_STATE" });
    exits.push(exit);
  })();
  equal(exits.length, 1);
  return exits[0];
};

const paid = { tag: "Succeeded", _1: true };
const memory = checkout(Memory)("order-42");
deepStrictEqual(run(memory), paid);
deepStrictEqual(run(memory), paid);

const store = checkout(Path("store.sqlite"))("order-42");
deepStrictEqual(run(store), paid);
deepStrictEqual(run(store), { tag: "Failed", _1: "Already paid" });
deepStrictEqual(run(checkout(Path("other.sqlite"))("order-42")), paid);

writeFileSync("broken.sqlite", "This file is not a SQLite database.");
const broken = run(checkout(Path("broken.sqlite"))("order-42"));
equal(broken.tag, "Died");
equal(broken._1.code, "ERR_SQLITE_ERROR");
