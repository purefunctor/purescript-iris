import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";
import * as Methods from "./output/Methods/index.js";

strictEqual(Main.direct(7), Methods.inspectAlias(7));
strictEqual(Main.detached(7), 9);
strictEqual(Main.increment(7), 8);
strictEqual(Main.hidden(7), Methods.hiddenAlias(7));
strictEqual(Main.external(7), Methods.externalAlias(7));
strictEqual(Main.ordinary(7), Methods.ordinaryAlias(7));
strictEqual(Main.caseArgument(7), 11);
strictEqual(Main.named(7), 22);
strictEqual(Main.imported(7), 9);
strictEqual(Main.foreignStep(7), 15);
strictEqual(Main.selected(7), 14);
strictEqual(Main.passed(7), 14);
strictEqual(Main.passedImport(7), 9);
strictEqual(Main.selectedFrom(Main.ops)(7), 14);
