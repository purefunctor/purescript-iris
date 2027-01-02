import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";
import * as Receiver from "./output/Receiver/index.js";

strictEqual(Main.checked(7), 15);
strictEqual(Main.directAlias(7), Receiver.inspectAlias(7));
strictEqual(Main.repeated(7), 31);
strictEqual(Main.viaAlias(7), 14);
strictEqual(Main.viaPartial(7), 11);
strictEqual(Main.callback(7), 14);
strictEqual(Main.nested(7), 28);
strictEqual(Main.uncurried(7), 2 * Receiver.inspect(7) - 3);
strictEqual(Main.composed(7), 11);
strictEqual(Main.addLimit(7), 11);
